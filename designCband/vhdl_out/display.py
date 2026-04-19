"""
plot_waveforms.py
Parse the GHDL VCD output from the ADC12DJ3200 Rx backend testbench
and render waveform plots (equivalent to Verdi/FSDB viewer).

Produces: waveforms_adc12dj3200.png
"""
import re
import sys
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from collections import OrderedDict

VCD_FILE = "tb_rx_backend.vcd"
OUT_PNG  = "waveforms_adc12dj3200.png"

# ── VCD Parser ──────────────────────────────────────────────────────
def parse_vcd(path):
    """Minimal VCD parser returning {signal_name: (times[], values[])}."""
    signals = {}        # id_code -> full_name
    id_width = {}       # id_code -> bit width
    traces = {}         # id_code -> [(time, value)]
    scope_stack = []
    current_time = 0

    with open(path, "r", errors="replace") as f:
        in_defs = True
        for line in f:
            line = line.strip()
            if not line:
                continue

            # ── Header / definition section ──
            if in_defs:
                if line.startswith("$scope"):
                    parts = line.split()
                    if len(parts) >= 3:
                        scope_stack.append(parts[2])
                elif line.startswith("$upscope"):
                    if scope_stack:
                        scope_stack.pop()
                elif line.startswith("$var"):
                    # $var wire 1 ! clk_lane $end
                    parts = line.split()
                    if len(parts) >= 5:
                        width = int(parts[2])
                        id_code = parts[3]
                        name = parts[4]
                        full = "/".join(scope_stack) + "/" + name if scope_stack else name
                        signals[id_code] = full
                        id_width[id_code] = width
                        traces[id_code] = []
                elif line.startswith("$enddefinitions"):
                    in_defs = False
                continue

            # ── Value change section ──
            if line.startswith("#"):
                current_time = int(line[1:])
            elif line.startswith("b") or line.startswith("B"):
                # Vector: bVALUE ID
                m = re.match(r"[bB]([01xXzZuU-]+)\s+(\S+)", line)
                if m:
                    val_str, id_code = m.group(1), m.group(2)
                    if id_code in traces:
                        traces[id_code].append((current_time, val_str))
            elif len(line) >= 2 and line[0] in "01xXzZuU":
                # Scalar: 0ID or 1ID
                val = line[0]
                id_code = line[1:]
                if id_code in traces:
                    traces[id_code].append((current_time, val))

    # Build result dict: full_name -> (times_ns, values)
    result = OrderedDict()
    for id_code, full_name in signals.items():
        raw = traces.get(id_code, [])
        if not raw:
            continue
        width = id_width.get(id_code, 1)
        times = []
        values = []
        for t, v in raw:
            times.append(t / 1e3)  # ps -> ns
            if width == 1:
                values.append(1 if v == "1" else 0)
            else:
                # Convert binary to signed integer
                clean = v.replace("x", "0").replace("X", "0").replace("z", "0").replace("Z", "0").replace("u", "0").replace("U", "0").replace("-", "0")
                if len(clean) == 0:
                    values.append(0)
                else:
                    uint_val = int(clean, 2)
                    # Treat as signed if MSB is set
                    if len(clean) >= width and clean[0] == "1" and width > 1:
                        uint_val -= (1 << width)
                    values.append(uint_val)
        result[full_name] = (np.array(times), np.array(values), width)
    return result


def find_signal(traces, pattern):
    """Find a signal by substring match (case-insensitive)."""
    pat = pattern.lower()
    for name, data in traces.items():
        if pat in name.lower():
            return name, data
    return None, None


# ── Main ────────────────────────────────────────────────────────────
print(f"Parsing {VCD_FILE} ...")
traces = parse_vcd(VCD_FILE)
print(f"  Found {len(traces)} signals")

# Signals of interest
SIGNAL_GROUPS = [
    ("Clocks & Reset", [
        ("clk_lane",   "clk_lane"),
        ("clk_core",   "clk_core"),
        ("rst_n",      "rst_n"),
    ]),
    ("JESD204B Control", [
        ("sysref",     "sysref"),
        ("sync_n",     "sync_n"),
        ("link_up",    "link_up"),
    ]),
    ("Lane 0 State", [
        ("aligned",    "gen_lanes(0)/lane_inst/aligned"),
        ("sample_vld", "gen_lanes(0)/lane_inst/sample_vld"),
    ]),
    ("DDC Input (12-bit signed)", [
        ("din_i",      "ddc_inst/din_i"),
        ("din_q",      "ddc_inst/din_q"),
    ]),
    ("NCO (sin/cos)", [
        ("nco_cos",    "ddc_inst/nco_cos"),
        ("nco_sin",    "ddc_inst/nco_sin"),
    ]),
    ("Mixer Output", [
        ("mix_i",      "ddc_inst/mix_i"),
        ("mix_q",      "ddc_inst/mix_q"),
    ]),
    ("Baseband Output (24-bit decimated)", [
        ("bb_i",       "/bb_i"),
        ("bb_q",       "/bb_q"),
        ("bb_vld",     "/bb_vld"),
    ]),
    ("TB Monitoring", [
        ("stim_sample",  "stim_sample"),
        ("bb_i_int",     "bb_i_int"),
        ("bb_q_int",     "bb_q_int"),
    ]),
]

# Collect found signals
found = []
for group_name, sigs in SIGNAL_GROUPS:
    for label, pattern in sigs:
        name, data = find_signal(traces, pattern)
        if data is not None:
            found.append((group_name, label, name, data))

if not found:
    print("ERROR: No matching signals found in VCD. Available signals:")
    for name in list(traces.keys())[:30]:
        print(f"  {name}")
    sys.exit(1)

print(f"  Plotting {len(found)} signals ...")

# ── Plot ────────────────────────────────────────────────────────────
fig, axes = plt.subplots(len(found), 1, figsize=(18, 2.2 * len(found)),
                         sharex=True, squeeze=False)
fig.suptitle(
    "TI ADC12DJ3200 Rx Backend — JESD204B Data Capture Waveforms\n"
    "6.4 GSPS, 12-bit, LMFS=8111, K=32 | C-Band 5 GHz tone (alias 1.4 GHz)",
    fontsize=13, fontweight="bold", y=0.995
)

colors_digital = "#2196F3"
colors_analog  = "#FF5722"
colors_analog2 = "#4CAF50"

prev_group = None
for idx, (group, label, fullname, (times, values, width)) in enumerate(found):
    ax = axes[idx, 0]

    is_digital = (width == 1)

    if is_digital:
        # Step plot for single-bit signals
        ax.step(times, values, where="post", color=colors_digital,
                linewidth=0.8)
        ax.set_ylim(-0.2, 1.5)
        ax.set_yticks([0, 1])
        ax.fill_between(times, values, step="post", alpha=0.15,
                         color=colors_digital)
    else:
        # Analog-style for multi-bit signals
        color = colors_analog if "q" not in label.lower() else colors_analog2
        ax.step(times, values, where="post", color=color, linewidth=0.6)
        ax.axhline(0, color="gray", linewidth=0.3, linestyle="--")

    # Group separator
    if group != prev_group:
        ax.set_title(f"── {group} ──", fontsize=9, fontweight="bold",
                     loc="left", color="#555")
        prev_group = group

    ax.set_ylabel(label, fontsize=8, rotation=0, ha="right", va="center")
    ax.tick_params(labelsize=7)
    ax.margins(x=0.005)

    # Show signal path as subtle annotation
    short_path = fullname.split("/")[-1] if "/" in fullname else fullname
    ax.annotate(short_path, xy=(1, 1), xycoords="axes fraction",
                fontsize=5, color="#999", ha="right", va="top")

axes[-1, 0].set_xlabel("Time (ns)", fontsize=10)

plt.tight_layout(rect=[0.06, 0, 1, 0.97])
plt.savefig(OUT_PNG, dpi=150, bbox_inches="tight",
            facecolor="white", edgecolor="none")
print(f"  Saved: {OUT_PNG}")
plt.close()
