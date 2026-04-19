#!/bin/bash
# =============================================================
# run_sim.sh
# Simulation runner for ADC12DJ3200 Rx backend testbench.
#
# Supports three simulator flows:
#   1. GHDL       (open-source, VCD output, convert to FSDB)
#   2. VCS        (Synopsys, native FSDB via Novas PLI)
#   3. Xcelium    (Cadence, native FSDB via Novas PLI)
#
# Usage:
#   ./run_sim.sh [ghdl|vcs|xcelium]
#
# Default: ghdl (works on any platform)
# =============================================================

set -e

VHDL_FILES="lane_rx.vhd jesd204b_link.vhd ddc_cband.vhd rx_backend_top.vhd"
TB_FILE="tb_rx_backend.vhd"
TOP="tb_rx_backend"
FSDB_FILE="${TOP}.fsdb"
VCD_FILE="${TOP}.vcd"
GHW_FILE="${TOP}.ghw"

SIM_MODE="${1:-ghdl}"

echo "============================================="
echo " ADC12DJ3200 Rx Backend Simulation"
echo " TI ADC12DJ3200 - JESD204B 8-lane, 12-bit"
echo " Simulator: ${SIM_MODE}"
echo "============================================="

case "${SIM_MODE}" in

# ---------------------------------------------------------
# GHDL: Open-source VHDL simulator
# Produces GHW (native) and VCD waveforms
# Convert VCD->FSDB with vcd2fsdb if Verdi is available
# ---------------------------------------------------------
ghdl)
    echo "[GHDL] Analyzing VHDL sources..."
    for f in ${VHDL_FILES}; do
        ghdl -a --std=08 --ieee=synopsys "$f"
    done
    ghdl -a --std=08 --ieee=synopsys "${TB_FILE}"

    echo "[GHDL] Elaborating ${TOP}..."
    ghdl -e --std=08 --ieee=synopsys "${TOP}"

    echo "[GHDL] Running simulation..."
    ghdl -r --std=08 --ieee=synopsys "${TOP}" \
        --wave="${GHW_FILE}" \
        --vcd="${VCD_FILE}" \
        --stop-time=20us \
        --disp-time

    echo "[GHDL] Waveforms written:"
    echo "  GHW: ${GHW_FILE}  (open with: gtkwave ${GHW_FILE})"
    echo "  VCD: ${VCD_FILE}  (open with: gtkwave ${VCD_FILE})"

    # Attempt VCD->FSDB conversion if vcd2fsdb is available
    if command -v vcd2fsdb &>/dev/null; then
        echo "[FSDB] Converting VCD -> FSDB..."
        vcd2fsdb "${VCD_FILE}" -o "${FSDB_FILE}"
        echo "[FSDB] ${FSDB_FILE} generated."
        echo "[FSDB] Open with: verdi -ssf ${FSDB_FILE} -sswr verdi_signals.tcl"
    else
        echo "[INFO] vcd2fsdb not found. Install Synopsys Verdi for FSDB conversion."
        echo "[INFO] Alternatively, open VCD directly in GTKWave or Verdi."
    fi
    ;;

# ---------------------------------------------------------
# VCS: Synopsys mixed-language simulator (native FSDB)
# ---------------------------------------------------------
vcs)
    if [ -z "${VERDI_HOME}" ]; then
        echo "[ERROR] VERDI_HOME not set. Source Synopsys environment first."
        exit 1
    fi

    NOVAS_TAB="${VERDI_HOME}/share/PLI/VCS/LINUX64/novas.tab"
    NOVAS_PLI="${VERDI_HOME}/share/PLI/VCS/LINUX64/pli.a"

    echo "[VCS] Compiling mixed VHDL + Verilog..."
    vcs -full64 -sverilog \
        -vhdl ${VHDL_FILES} ${TB_FILE} \
        fsdb_dump.v \
        -P "${NOVAS_TAB}" "${NOVAS_PLI}" \
        -top "${TOP}" \
        -debug_access+all \
        -o simv \
        -l compile.log

    echo "[VCS] Running simulation..."
    ./simv -l sim.log +fsdb+autoflush

    echo "[VCS] FSDB waveform: ${FSDB_FILE}"
    echo "[VCS] Open with: verdi -ssf ${FSDB_FILE} -sswr verdi_signals.tcl"
    ;;

# ---------------------------------------------------------
# Xcelium: Cadence mixed-language simulator (native FSDB)
# ---------------------------------------------------------
xcelium)
    if [ -z "${VERDI_HOME}" ]; then
        echo "[WARN] VERDI_HOME not set. FSDB may not be generated."
    fi

    echo "[Xcelium] Compiling and running..."
    xrun -access +rwc \
        ${VHDL_FILES} ${TB_FILE} \
        fsdb_dump.v \
        -top "${TOP}" \
        -loadpli1 libnovas:novas_pli_init \
        -input "run -all; exit" \
        -l xrun.log

    echo "[Xcelium] FSDB waveform: ${FSDB_FILE}"
    echo "[Xcelium] Open with: verdi -ssf ${FSDB_FILE} -sswr verdi_signals.tcl"
    ;;

*)
    echo "Usage: $0 [ghdl|vcs|xcelium]"
    echo "  ghdl    - Open-source (VCD/GHW output, optional FSDB conversion)"
    echo "  vcs     - Synopsys VCS (native FSDB via Novas PLI)"
    echo "  xcelium - Cadence Xcelium (native FSDB via Novas PLI)"
    exit 1
    ;;
esac

echo "============================================="
echo " Simulation complete."
echo "============================================="
