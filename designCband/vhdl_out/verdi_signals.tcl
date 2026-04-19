# =============================================================
# verdi_signals.tcl
# Verdi / nWave signal setup script for ADC12DJ3200 Rx backend.
#
# Launch:  verdi -ssf tb_rx_backend.fsdb -sswr verdi_signals.tcl
# =============================================================

# --- Open the FSDB ---
wvOpenFile "tb_rx_backend.fsdb"

# =====================================================
# Group 1: Clocks, Reset, Control
# =====================================================
wvAddGroup "Clocks & Control"
wvAddSignal "/tb_rx_backend/clk_lane"
wvAddSignal "/tb_rx_backend/clk_core"
wvAddSignal "/tb_rx_backend/rst_n"
wvAddSignal "/tb_rx_backend/sysref"
wvAddSignal "/tb_rx_backend/sync_n"
wvAddSignal "/tb_rx_backend/link_up"

# =====================================================
# Group 2: JESD204B Lane Interface (Lane 0 representative)
# =====================================================
wvAddGroup "JESD204B Lane 0"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/state"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/rx_data"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/rx_valid"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/rx_charisk"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/sample_out"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/sample_vld"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/aligned"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/frame_cnt"
wvAddSignal "/tb_rx_backend/dut/gen_lanes(0)/lane_inst/ila_cnt"

# =====================================================
# Group 3: Lane Alignment Status (all 8 lanes)
# =====================================================
wvAddGroup "Lane Alignment"
wvAddSignal "/tb_rx_backend/dut/lane_aligned_vec"
wvAddSignal "/tb_rx_backend/dut/lane_valid_vec"

# =====================================================
# Group 4: JESD204B Link Controller
# =====================================================
wvAddGroup "Link Controller"
wvAddSignal "/tb_rx_backend/dut/link_inst/all_aligned"
wvAddSignal "/tb_rx_backend/dut/link_inst/sysref_edge"
wvAddSignal "/tb_rx_backend/dut/link_inst/lmfc_cnt"
wvAddSignal "/tb_rx_backend/dut/link_inst/link_up_i"
wvAddSignal "/tb_rx_backend/dut/link_inst/sample_i"
wvAddSignal "/tb_rx_backend/dut/link_inst/sample_q"
wvAddSignal "/tb_rx_backend/dut/link_inst/sample_vld"

# =====================================================
# Group 5: DDC - NCO
# =====================================================
wvAddGroup "DDC NCO"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/nco_acc"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/nco_cos"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/nco_sin"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/nco_ftw"

# =====================================================
# Group 6: DDC - Mixer
# =====================================================
wvAddGroup "DDC Mixer"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/din_i"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/din_q"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/din_vld"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/mix_i"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/mix_q"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/mix_vld"

# =====================================================
# Group 7: DDC - CIC Decimator
# =====================================================
wvAddGroup "DDC CIC"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/decim_cnt"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/decim_vld"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/integ_i(0)"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/integ_q(0)"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/integ_i(3)"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/integ_q(3)"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/comb_i(3)"
wvAddSignal "/tb_rx_backend/dut/ddc_inst/comb_q(3)"

# =====================================================
# Group 8: Baseband Output (final)
# =====================================================
wvAddGroup "Baseband Output"
wvAddSignal "/tb_rx_backend/bb_i"
wvAddSignal "/tb_rx_backend/bb_q"
wvAddSignal "/tb_rx_backend/bb_vld"
wvAddSignal "/tb_rx_backend/bb_i_int"
wvAddSignal "/tb_rx_backend/bb_q_int"
wvAddSignal "/tb_rx_backend/bb_out_count"

# =====================================================
# Group 9: Stimulus Monitoring
# =====================================================
wvAddGroup "Stimulus"
wvAddSignal "/tb_rx_backend/stim_sample"
wvAddSignal "/tb_rx_backend/sample_count"
wvAddSignal "/tb_rx_backend/phase_acc"

# --- Display formatting ---
# Set analog waveform display for key signals
wvSetRadix "/tb_rx_backend/bb_i" -signed
wvSetRadix "/tb_rx_backend/bb_q" -signed
wvSetRadix "/tb_rx_backend/bb_i_int" -signed
wvSetRadix "/tb_rx_backend/bb_q_int" -signed
wvSetRadix "/tb_rx_backend/stim_sample" -signed
wvSetRadix "/tb_rx_backend/dut/ddc_inst/nco_cos" -signed
wvSetRadix "/tb_rx_backend/dut/ddc_inst/nco_sin" -signed
wvSetRadix "/tb_rx_backend/dut/ddc_inst/mix_i" -signed
wvSetRadix "/tb_rx_backend/dut/ddc_inst/mix_q" -signed
wvSetRadix "/tb_rx_backend/dut/ddc_inst/din_i" -signed
wvSetRadix "/tb_rx_backend/dut/ddc_inst/din_q" -signed

# Analog overlay for baseband I/Q
wvSetRenderMode "/tb_rx_backend/bb_i_int" -analog
wvSetRenderMode "/tb_rx_backend/bb_q_int" -analog
wvSetRenderMode "/tb_rx_backend/stim_sample" -analog
wvSetRenderMode "/tb_rx_backend/dut/ddc_inst/nco_cos" -analog
wvSetRenderMode "/tb_rx_backend/dut/ddc_inst/nco_sin" -analog
wvSetRenderMode "/tb_rx_backend/dut/ddc_inst/mix_i" -analog
wvSetRenderMode "/tb_rx_backend/dut/ddc_inst/mix_q" -analog

# Zoom to show full simulation
wvZoomAll
