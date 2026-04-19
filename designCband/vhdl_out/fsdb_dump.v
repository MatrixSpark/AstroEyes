// =============================================================
// fsdb_dump.v
// Verilog top-level wrapper for FSDB waveform dumping.
//
// This module is compiled alongside the VHDL testbench
// in mixed-language simulators (VCS, Xcelium, QuestaSim).
//
// It calls Synopsys Novas FSDB PLI routines to capture the
// full signal hierarchy into an FSDB file viewable in Verdi.
//
// Usage (VCS example):
//   vcs -full64 -sverilog fsdb_dump.v \
//       -vhdl tb_rx_backend.vhd lane_rx.vhd jesd204b_link.vhd \
//             ddc_cband.vhd rx_backend_top.vhd \
//       -P ${VERDI_HOME}/share/PLI/VCS/LINUX64/novas.tab \
//          ${VERDI_HOME}/share/PLI/VCS/LINUX64/pli.a \
//       -o simv
//   ./simv
//
// For Xcelium:
//   xrun -access +rwc fsdb_dump.v \
//        tb_rx_backend.vhd lane_rx.vhd jesd204b_link.vhd \
//        ddc_cband.vhd rx_backend_top.vhd \
//        -loadpli1 libnovas:novas_pli_init
//
// Target ADC: TI ADC12DJ3200 (SLVSEZ4)
// =============================================================

`timescale 1ns / 1ps

module fsdb_dump;

    // ---- FSDB dumping ----
    initial begin
        // Set FSDB output filename
        $fsdbDumpfile("tb_rx_backend.fsdb");

        // Dump full hierarchy from the VHDL testbench root
        // Depth 0 = all levels
        $fsdbDumpvars(0, "tb_rx_backend");

        // Also enable dumping of VHDL signals (arrays, records)
        $fsdbDumpSVA;

        $display("[FSDB] Waveform capture started: tb_rx_backend.fsdb");
        $display("[FSDB] Target device: TI ADC12DJ3200");
        $display("[FSDB] JESD204B LMFS=8111, K=32, 12-bit @ 6.4 GSPS");
    end

    // ---- VCD fallback (for simulators without FSDB support) ----
    // Guarded by +define+USE_VCD on the compile line
    `ifdef USE_VCD
    initial begin
        $dumpfile("tb_rx_backend.vcd");
        $dumpvars(0, tb_rx_backend);
        $display("[VCD] Waveform capture started: tb_rx_backend.vcd");
    end
    `endif

endmodule
