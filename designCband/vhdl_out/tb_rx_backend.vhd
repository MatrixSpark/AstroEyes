-- =============================================================
-- Testbench: tb_rx_backend
-- Simulates the TI ADC12DJ3200 JESD204B Rx backend pipeline.
--
-- Stimulus:
--   1. Assert reset, release
--   2. Drive JESD204B CGS (K28.5 comma) on all 8 lanes
--   3. Drive ILA sequence (4 multiframes of K_FRAMES=32)
--   4. Inject synthesised C-band tone (5.0 GHz alias) as 12-bit
--      samples through the JESD204B lanes
--   5. Pulse SYSREF for LMFC alignment
--   6. Observe DDC baseband I/Q output
--
-- Waveform output:
--   VCD  -> tb_rx_backend.vcd  (standard, open-source viewers)
--   FSDB -> tb_rx_backend.fsdb (Synopsys Verdi / nWave)
--
-- The FSDB calls are wrapped in Verilog PLI via fsdb_dump.v
-- (for simulators with Novas/FSDB support: VCS, Xcelium, etc.)
-- For GHDL/open-source flow, VCD is always generated.
-- =============================================================
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

entity tb_rx_backend is
end entity tb_rx_backend;

architecture sim of tb_rx_backend is

    -- ===== Constants =====
    constant NUM_LANES  : natural := 8;
    constant DATA_WIDTH : natural := 12;
    constant NCO_WIDTH  : natural := 32;
    constant CIC_STAGES : natural := 4;
    constant CIC_DECIM  : natural := 8;
    constant BB_WIDTH   : natural := DATA_WIDTH + CIC_STAGES * 3;  -- 24

    -- Clock period: 400 MHz core/lane clock = 2.5 ns
    constant CLK_PERIOD : time := 2.5 ns;

    -- JESD204B K28.5 comma character
    constant K28_5      : std_logic_vector(7 downto 0) := x"BC";
    constant K_FRAMES   : natural := 32;

    -- ADC12DJ3200: Fs = 6.4 GSPS, C-band centre = 5.0 GHz
    -- Alias in 1st Nyquist: f_alias = 6.4 - 5.0 = 1.4 GHz
    -- NCO FTW = round(1.4e9 / 6.4e9 * 2^32) = 0x38000000
    constant NCO_FTW    : std_logic_vector(31 downto 0) := x"38000000";

    -- Tone frequency for stimulus (5.0 GHz -> alias 1.4 GHz)
    -- Phase increment per 400 MHz clock tick (processing 1 sample/clk in this TB)
    -- delta_phi = 2*pi * 1.4e9 / 400e6 = 2*pi * 3.5
    -- We use integer phase stepping in 12-bit space
    constant TONE_FREQ_HZ : real := 1.4e9;
    constant PROC_CLK_HZ  : real := 400.0e6;

    -- ===== DUT signals =====
    signal clk_lane     : std_logic := '0';
    signal clk_core     : std_logic := '0';
    signal rst_n        : std_logic := '0';

    signal gt_rxdata    : std_logic_vector(NUM_LANES * 32 - 1 downto 0) := (others => '0');
    signal gt_rxvalid   : std_logic_vector(NUM_LANES - 1 downto 0) := (others => '0');
    signal gt_rxcharisk  : std_logic_vector(NUM_LANES * 4 - 1 downto 0) := (others => '0');

    signal sysref       : std_logic := '0';
    signal sync_n       : std_logic;
    signal nco_ftw_sig  : std_logic_vector(NCO_WIDTH - 1 downto 0) := NCO_FTW;
    signal link_up      : std_logic;

    signal bb_i         : std_logic_vector(BB_WIDTH - 1 downto 0);
    signal bb_q         : std_logic_vector(BB_WIDTH - 1 downto 0);
    signal bb_vld       : std_logic;

    -- ===== Monitoring signals for waveform viewing =====
    signal bb_i_int     : integer := 0;
    signal bb_q_int     : integer := 0;
    signal sample_count : integer := 0;
    signal bb_out_count : integer := 0;
    signal phase_acc    : real := 0.0;
    signal stim_sample  : integer := 0;

    -- Simulation control
    signal sim_done     : boolean := false;

begin

    -- ===== Clock generation =====
    clk_lane <= not clk_lane after CLK_PERIOD / 2 when not sim_done else '0';
    clk_core <= not clk_core after CLK_PERIOD / 2 when not sim_done else '0';

    -- ===== DUT instantiation =====
    dut : entity work.rx_backend_top
        generic map (
            NUM_LANES  => NUM_LANES,
            DATA_WIDTH => DATA_WIDTH,
            NCO_WIDTH  => NCO_WIDTH,
            CIC_STAGES => CIC_STAGES,
            CIC_DECIM  => CIC_DECIM
        )
        port map (
            clk_lane     => clk_lane,
            clk_core     => clk_core,
            rst_n        => rst_n,
            gt_rxdata    => gt_rxdata,
            gt_rxvalid   => gt_rxvalid,
            gt_rxcharisk => gt_rxcharisk,
            sysref       => sysref,
            sync_n       => sync_n,
            nco_ftw      => nco_ftw_sig,
            link_up      => link_up,
            bb_i         => bb_i,
            bb_q         => bb_q,
            bb_vld       => bb_vld
        );

    -- ===== Convert baseband to integer for easy waveform viewing =====
    process(clk_core)
    begin
        if rising_edge(clk_core) then
            if bb_vld = '1' then
                bb_i_int    <= to_integer(signed(bb_i));
                bb_q_int    <= to_integer(signed(bb_q));
                bb_out_count <= bb_out_count + 1;
            end if;
        end if;
    end process;

    -- ================================================================
    -- Main stimulus process
    -- Models the ADC12DJ3200 JESD204B output sequence:
    --   Phase 1: Reset
    --   Phase 2: CGS - K28.5 comma characters on all lanes
    --   Phase 3: ILA - 4 multiframes (128 frames total)
    --   Phase 4: SYSREF pulse for LMFC alignment
    --   Phase 5: Data - synthesised 5 GHz tone (aliased to 1.4 GHz)
    -- ================================================================
    stim_proc : process
        variable seed1    : integer := 42;
        variable seed2    : integer := 137;
        variable rand_val : real;
        variable phase    : real := 0.0;
        variable tone_val : integer;
        variable sample12 : std_logic_vector(11 downto 0);
    begin
        -- ===== Phase 1: Reset =====
        report "TB: Asserting reset..." severity note;
        rst_n       <= '0';
        gt_rxvalid  <= (others => '0');
        gt_rxcharisk <= (others => '0');
        gt_rxdata   <= (others => '0');
        sysref      <= '0';
        wait for 10 * CLK_PERIOD;
        rst_n <= '1';
        wait for 2 * CLK_PERIOD;

        -- ===== Phase 2: CGS - send K28.5 commas =====
        report "TB: Phase 2 - CGS (K28.5 comma sync)..." severity note;
        for cyc in 0 to 15 loop
            gt_rxvalid <= (others => '1');
            -- All lanes: K28.5 in byte 0, charisk(0)=1
            for lane in 0 to NUM_LANES - 1 loop
                gt_rxdata(lane * 32 + 7 downto lane * 32) <= K28_5;
                gt_rxdata(lane * 32 + 31 downto lane * 32 + 8) <= x"000000";
                gt_rxcharisk(lane * 4) <= '1';
                gt_rxcharisk(lane * 4 + 3 downto lane * 4 + 1) <= "000";
            end loop;
            wait for CLK_PERIOD;
        end loop;

        -- ===== Phase 3: ILA - 4 multiframes of normal data =====
        report "TB: Phase 3 - ILA (4 multiframes)..." severity note;
        for mf in 0 to 3 loop
            for frm in 0 to K_FRAMES - 1 loop
                gt_rxvalid <= (others => '1');
                for lane in 0 to NUM_LANES - 1 loop
                    -- ILA data: ramp pattern per lane
                    gt_rxdata(lane * 32 + 31 downto lane * 32) <=
                        std_logic_vector(to_unsigned(mf * 256 + frm * 8 + lane, 32));
                    gt_rxcharisk(lane * 4 + 3 downto lane * 4) <= "0000";
                end loop;
                wait for CLK_PERIOD;
            end loop;
        end loop;

        -- ===== Phase 4: SYSREF pulse =====
        report "TB: Phase 4 - SYSREF pulse for LMFC alignment..." severity note;
        sysref <= '1';
        wait for CLK_PERIOD;
        sysref <= '0';
        wait for 2 * CLK_PERIOD;

        -- ===== Phase 5: Data - C-band tone through JESD204B =====
        report "TB: Phase 5 - Injecting 5 GHz tone (1.4 GHz alias)..." severity note;
        report "TB: Running 2048 data samples..." severity note;

        phase := 0.0;
        for samp in 0 to 2047 loop
            -- Synthesise 12-bit signed sample: 5 GHz tone aliased to 1.4 GHz
            -- At 6.4 GSPS: phase_step = 2*pi * 5.0e9 / 6.4e9 per ADC sample
            -- But we're clocking at 400 MHz (1 sample per lane per clock)
            -- so phase_step = 2*pi * 1.4e9 / 400e6 per TB clock
            tone_val := integer(1800.0 * sin(phase));
            -- Clamp to 12-bit signed range [-2048, 2047]
            if tone_val > 2047 then
                tone_val := 2047;
            elsif tone_val < -2048 then
                tone_val := -2048;
            end if;
            sample12 := std_logic_vector(to_signed(tone_val, 12));
            stim_sample <= tone_val;

            -- Drive all 8 lanes with the same sample (simplified)
            -- In real hardware, lanes carry time-interleaved slices
            for lane in 0 to NUM_LANES - 1 loop
                gt_rxdata(lane * 32 + 11 downto lane * 32) <= sample12;
                gt_rxdata(lane * 32 + 31 downto lane * 32 + 12) <= (others => '0');
                gt_rxcharisk(lane * 4 + 3 downto lane * 4) <= "0000";
            end loop;
            gt_rxvalid <= (others => '1');
            sample_count <= samp;

            -- Advance phase
            phase := phase + (2.0 * MATH_PI * TONE_FREQ_HZ / PROC_CLK_HZ);
            -- Wrap phase to [-pi, pi] to avoid precision loss
            if phase > 2.0 * MATH_PI then
                phase := phase - 2.0 * MATH_PI;
            end if;
            phase_acc <= phase;

            wait for CLK_PERIOD;
        end loop;

        -- ===== Drain pipeline =====
        report "TB: Draining pipeline..." severity note;
        gt_rxvalid <= (others => '0');
        wait for 64 * CLK_PERIOD;

        -- ===== Summary =====
        report "TB: Simulation complete." severity note;
        report "TB: Total baseband output samples = " & integer'image(bb_out_count) severity note;
        report "TB: Expected ~" & integer'image(2048 / CIC_DECIM) & " decimated samples" severity note;

        sim_done <= true;
        wait;
    end process stim_proc;

    -- ===== SYSREF periodic re-pulse (every 1024 clocks for robustness) =====
    sysref_gen : process
    begin
        wait until rst_n = '1';
        wait for 200 * CLK_PERIOD;  -- initial delay
        loop
            if sim_done then
                wait;
            end if;
            sysref <= '1';
            wait for CLK_PERIOD;
            sysref <= '0';
            wait for 1023 * CLK_PERIOD;
        end loop;
    end process sysref_gen;

end architecture sim;
