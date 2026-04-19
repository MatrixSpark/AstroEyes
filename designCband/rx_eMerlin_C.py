"""
rx_eMerlin_C.py
Example: 15K cryogenic 20dB gain low noise InP HEMT LNA S-parameter.
Outputs S-parameter data as JSON for use in a Vue.js frontend, including Smith chart data.
"""
import skrf as rf
import numpy as np
import json

# Example S-parameters for a 2-port 15K cryogenic 20dB gain InP HEMT LNA
gain_db = 20
s21_linear = 10**(gain_db/20)
frequency = rf.Frequency(4.5, 5.5, 201, unit='ghz')  # 4.5-5.5 GHz
freqs = frequency.f
freqs_norm = np.linspace(0, 1, frequency.npoints)

# S-parameter matrix: [S11, S21; S12, S22]
# Frequency-dependent S-parameters for a realistic Smith chart trace
# S11: interference ripple from mismatch between LNA input and feed
s11_base = 0.12 - 0.04 * freqs_norm
s11_ripple = 0.06 * np.sin(8 * np.pi * freqs_norm) + 0.03 * np.sin(14 * np.pi * freqs_norm)
s11_mag = np.clip(s11_base + s11_ripple, 0.02, 0.35)
s11_phase = np.linspace(-np.pi/3, 2*np.pi, frequency.npoints) + 0.4 * np.sin(6 * np.pi * freqs_norm)
s11 = s11_mag * np.exp(1j * s11_phase)

# S21: 20 dB gain with slight frequency roll-off and phase shift
s21_mag = s21_linear * (1 - 0.05 * freqs_norm)
s21_phase = np.linspace(0, -np.pi/4, frequency.npoints)
s21 = s21_mag * np.exp(1j * s21_phase)

# S12: isolation, small and frequency-dependent
s12_mag = 0.001 * (1 + 0.5 * freqs_norm)
s12_phase = np.linspace(np.pi/2, np.pi, frequency.npoints)
s12 = s12_mag * np.exp(1j * s12_phase)

# S22: magnitude sweeps from 0.08 to 0.20, phase rotates
s22_mag = 0.08 + 0.12 * freqs_norm
s22_phase = np.linspace(-np.pi/6, -2*np.pi/3, frequency.npoints)
s22 = s22_mag * np.exp(1j * s22_phase)

# Convert S-parameters to dB and phase (degrees)
def db(arr):
    return 20 * np.log10(np.abs(arr))
def phase(arr):
    return np.angle(arr, deg=True)

def smith_coords(arr):
    # Returns real and imaginary parts for Smith chart
    return {"re": np.real(arr).tolist(), "im": np.imag(arr).tolist()}

output = {
    "frequency_GHz": freqs.tolist(),
    "S11_dB": db(s11).tolist(),
    "S11_phase": phase(s11).tolist(),
    "S21_dB": db(s21).tolist(),
    "S21_phase": phase(s21).tolist(),
    "S12_dB": db(s12).tolist(),
    "S12_phase": phase(s12).tolist(),
    "S22_dB": db(s22).tolist(),
    "S22_phase": phase(s22).tolist(),
    "S11_smith": smith_coords(s11),
    "S22_smith": smith_coords(s22)
}

with open("rx_eMerlin_C_sparams.json", "w") as f:
    json.dump(output, f, indent=2)

print("S-parameter data from rx_eMerlin_C_sparams.json")
