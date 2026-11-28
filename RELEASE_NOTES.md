# NyashkEQ v2.2.4

- **The dynamic range handle no longer "disappears under the dot".** When you drag the range from below upward (or from above downward) it passes through 0, and for that moment the band stopped being dynamic: the handle vanished and the drag broke off. Now the handle stays while you drag it and passes straight through the dot. The same in spectral mode.
- **Linear Phase: the curve shows what really plays.** Linear phase is a FIR kernel of limited length (Resolution), so narrow bands in the lows come out shallower and wider than the ideal curve. For example, a −12 dB bell with Q 20 at 80 Hz really gives only −3.8 dB at Medium. Before, the EQ drew the ideal −12; now it draws the kernel's real response (matches the sound to 0.01 dB). For precise narrow bands in the lows, set Resolution higher (Very High / Maximum) or use Zero Latency / Natural Phase.
- New test: narrow bands (Q 30 notch, Q 20–40 bells, 96 dB/oct cut) play exactly what is drawn in every phase mode.
- Band panel: the knobs moved a little so the Q knob no longer touches the buttons on the right, and the GQ button sits above the Q knob instead of on its label.

## NyashkEQ 2.2.3

- **The analyser shows the correct peak level.** Before, narrow peaks (a pure tone, 808 harmonics) were drawn up to ~5 dB lower than they are because of smoothing between neighbouring points. Up to another 1.4 dB was lost when a tone fell between two FFT bins. Now the level of a tone is accurate to ±0.5 dB at every resolution (Low…Max) and at 44.1/48/96 kHz. The frequencies were already correct.
- The spectrum is drawn with twice as many points, so the lows (30–100 Hz) are more detailed.
- **The curve in Zero Latency = what actually plays.** Near Nyquist (above ~15 kHz at 44.1/48 kHz) a digital filter cannot exactly match an analog one. Before, the EQ drew the ideal analog curve while it sounded slightly different. Now Zero Latency draws the real response of the filter (as Pro-Q does). In Natural / Linear Phase the sound is corrected to the analog curve anyway.
- **More accurate filters in Zero Latency.** A new fit of the digital sections, where the errors of the sections cancel each other out. The error below 12 kHz is several times smaller: for example, a wide 48 dB/oct BandPass at 10 kHz was 10 dB off, now it is under 2 dB. A band at the top no longer shifts the bass level (before, a high shelf at 10 kHz could shift the whole low end by 1–2.5 dB).
- The heavy filter fit is no longer done for all bands at once when a preset loads: one band per step, with no risk of crackles at small buffer sizes.

## NyashkEQ 2.2.2

- **A crisper main curve.** Removed the soft glow around the line that made it look "soapy". It is now one crisp line.
- **The exact shape of narrow bands.** The curve is computed at about one point per pixel (1440 points instead of 360). Before, a narrow cut (Q 40, −12 dB) could be drawn at only −7 dB, now the error is no more than ~0.5 dB. The sound did not change, only how the EQ draws the curve.

## NyashkEQ 2.2.1

- **Ctrl+Z / Alt+Z on Linux (Bitwig):** when the mouse is over the plugin and you hold Ctrl or Alt, the keys go to the plugin: Ctrl+Z / Alt+Z undo, Ctrl+Y / Ctrl+Shift+Z redo. Without Ctrl / Alt the keys still go to the DAW (space = play).
- The modifiers are read from the key itself, so an Alt pressed before the plugin took the keyboard works too.

## NyashkEQ 2.2.0

Even more details, as in familiar professional EQs:

- **Spectrum Grab for real.** Hold the mouse still in the spectrum (below the line) for a second: the spectrum freezes, the bands dim, and frequency labels (or notes with the piano) appear on the main peaks. Grab a peak and drag it down / up: a Bell appears with a Q matching the width of the peak. Moving the mouse above the spectrum turns the mode off. **Click and hold** in the spectrum: the permanent mode (blue), you can drag several peaks, click the background to exit.
- **The frequency under the mouse** on the scale at the bottom (with the piano: the note too, and the key lights up).
- **Frequency zoom:** drag the frequency scale up / down (zoom at that point), left / right (pan), double-click the scale: back to the full range.
- **FREEZE:** a click turns it on / off; if held, it is frozen only while you hold it. When frozen, the ANALYZER button shows a blue line.
- **Undo / redo from the keyboard:** Ctrl+Z or Alt+Z: undo (for example, bring back a deleted point), Ctrl+Shift+Z, Alt+Shift+Z or Ctrl+Y: redo. Works with the Ukrainian keyboard layout too. A click on the plugin gives it the keyboard, and keys it does not need (space etc.) pass on to the DAW.
- Deleting a point and then pressing Ctrl+Z now brings back exactly that point (before, it could undo one step too many).
- **A click on a band's coloured area** selects it, the wheel over a band changes its Q, Alt + Ctrl + wheel: gain traded for dynamics.
- **Knobs:** double-click: type a value, Ctrl + click: default.
- **Frequency can be entered as a note:** A4, C#2, Bb3, C#2+13 (cents), and also 2k, 2.5 kHz.

## NyashkEQ 2.1.0

Working with points is now like in familiar professional EQs:

- **One click** on the graph adds a band (when nothing is selected); drag the curve line up / down and a band appears right there. Under the mouse you can see which curve will be created.
- The far left / right edge: Low Cut / High Cut, the ends of the line: shelves, the bottom edge: Notch. Alt: a dynamic band, Alt + Shift: a spectral one.
- Near a point on hover: the values (frequency, gain, Q, the note with the piano) and buttons: bypass, solo, shape, slope (cuts), menu, delete. The values can be dragged, scrolled with the wheel, double-click: type a number.
- **Solo**: hold the headphones and drag: left / right for frequency, up / down for the listening level, Ctrl: Q. The other bands dim.
- Points: Ctrl + click adds to the selection, Shift + click: a range, Alt + click: bypass, Ctrl + Alt + click: next shape, Alt + Shift + click: next slope, double-click: type values.
- Dragging: Ctrl + vertical: Q, Alt: one axis only, Shift: fine. Wheel: Q (on cuts: slope), Ctrl + wheel: gain, Alt + wheel: dynamics.
- A compact band panel under the selected point: shape, slope, FREQ / GAIN (with the dynamics ring, buttons to turn off dynamics and the spectral mode) / Q, GQ, channels, SPLIT (L/R or M/S), solo, dynamics panel ».
- Copy / paste bands (right-click), even between different copies of the plugin.
- The display range expands by itself when the curve goes past the edge. The analyser opens on hover.
- A new look: a full-window display, thin top and bottom text control rows, a meter column on the right, each band filled with its own colour, dynamics shown as a fill, flat points and knobs (a thin ring, the value inside), the Inter font (SIL OFL), flat buttons and panels with a soft shadow.
- Fixed: a quick drag of the line sometimes did not create a band; a double-click on a point immediately closed the value entry.

## NyashkEQ 2.0.1

- The band panel is now in its own strip under the graph and no longer covers the curve.
- Hovering a point shows buttons: on/off, solo (headphones, hold), shape, dynamics, delete.
- The tooltip with the values is shown under the point.

## NyashkEQ 2.0.0

A completely new equaliser (settings from 1.x are not carried over).

- 24 bands, 10 shapes (bell, shelves, cuts, notch, band pass, tilt, flat tilt, all pass), slopes of 6–96 dB/oct and brickwall, 10 Hz–30 kHz, ±30 dB.
- Dynamic EQ on every band with gain: ±30 dB range, auto or manual threshold, attack / release, triggered by the band or free (its own cuts), external sidechain, band listening.
- Modes: Zero Latency, Natural Phase (≈ 8 ms, exact analog magnitude and phase), Linear Phase (5 resolutions).
- Every band: Stereo / L / R / Mid / Side.
- Character (Clean / Subtle / Warm), Auto Gain, Gain Scale, output / pan / phase, pre / post / SC analyser, A/B, undo / redo.
- Spectral dynamics: inside a band only the frequencies that jump out (resonances, harshness) are compressed, with Density and Tilt.
- Analyser: Pre / Post / SC, 60/90/120 dB range, Low…Maximum resolution, speed, tilt, Freeze, Spectrum Grab (drag a spectrum peak and a band appears), Collisions, EQ Match to the sidechain.
- EQ Sketch (draw a curve and the bands are fitted for you), a piano scale with snapping to notes.
- An interface like familiar EQs: a floating band panel (shape, slope, FREQ / GAIN / Q, a dynamics ring around GAIN, a DYNAMICS » panel), a processing mode menu with the Linear Phase resolution and the latency of each.
- Linux: fixed a window library bug that made a held left mouse button read as Alt.

## NyashkEQ 1.0.9

- The spectrum behind the EQ curve is now smooth: a curve runs between the FFT bins instead of straight segments, peaks are round, with no "steps" or corners.

## NyashkEQ 1.0.8

- Several copies of the plugin in one project now open instantly: before, the second window took up to 1.5 s to open, and closing any window blocked the DAW for up to 1 s (a window waited for every window of our plugins in the process to close, not just its own). Because of this the first window in Bitwig could disappear for a second.

## NyashkEQ 1.0.7

- Oversampling is now flat up to 20 kHz at 44.1 kHz (a new polyphase half-band filter, images more than 100 dB down). Before, the top end was dulled at 44.1 kHz: −0.6 dB at 18 kHz and ≈ −5 dB at 20 kHz.
- Protection against NaN / inf from the host: one "broken" sample no longer breaks the plugin for good (before, the filters stayed stuck at NaN and the sound was gone until a restart).

## NyashkEQ 1.0.6

- High-frequency bells now have the same shape as analog ones all the way up to Nyquist: at 44.1/48 kHz a high bell no longer "cramps". For example, a +12 dB bell at 12 kHz gives +8.5 dB at 16 kHz, and +8.6 dB at 96 kHz too (before, it was +4.4 dB at 44.1 kHz).

## NyashkEQ 1.0.5

- ANALOG switches without a click (the signal now always takes the same oversampled path, the saturation fades in / out), and all switch fades are S-shaped over 10 ms (a large EQ boost switched in or out no longer leaves a faint corner).

## NyashkEQ 1.0.4

- **Click-free switching:** Bypass, EQ IN and the high- / low-pass on-off buttons now fade over 5-10 ms, and the filters keep running underneath, so switching during playback no longer clicks (bypass used to cut over hard and the filters restarted from a stale state).
- New behaviour tests: bell bandwidth follows Q, peak gain exact up to 12 kHz at 44.1 / 48 / 96 kHz, filter corners at -3 dB with 12 / 18 dB per octave, analog stage clean at low level and mild when hot, fast automation without zipper noise.

## NyashkEQ 1.0.3

- Frequency grid labels read 1k / 2k / 10k instead of 1.00k / 2.00k / 10.00k; the level scale shows a plain 0 instead of +0.

## NyashkEQ 1.0.2

- **Points stay inside the graph.** At 20 Hz, 20 kHz or full boost/cut the band points sat half on the frame, and their labels and values went outside the graph or over the hint text. Points are now kept inside, the label moves below the point when there is no room above, the value on hover goes wherever there is room (never outside), and both have a dark backing so they stay readable where the curve runs through them.
- The "drag the points" hint moved to the header, so the points no longer run over it.

## NyashkEQ 1.0.1

- **Alt-tab fix (Linux):** after alt-tab, minimising or covering the window, parts of the picture (backgrounds, knobs, images) could stay blank until something on them moved. The window is now drawn again in full whenever the system throws its contents away, and pictures are no longer lost while the window is hidden or a frame is skipped.
- Smoother images in the CPU renderer (used when Vulkan is not available): pictures drawn smaller than their real size, such as knobs and photos, are now scaled with mipmaps instead of picking single pixels, so they no longer look grainy or jagged.
- **Display fix:** the built-in CPU renderer (used when Vulkan is not available) drew pixels on the shared edges of triangles twice, which showed as brighter seams and specks in see-through fills (spectra, curves, bars). It now uses an exact fill rule like a GPU: every pixel is drawn once, without holes.
- The live spectrum is drawn one column per pixel (loudest bin) as a clean solid fill: no more over-bright, flickering top edge or stray dots, and the grid stays visible over it.
- Value boxes have a small gap between them, and a value that would not fit its box is drawn smaller instead of running over the frame.
- Clicking a value box and pressing Enter no longer changes a value whose unit matters (for example "1.03 s" was read back as 1.03 ms).
- No more "-0.0" read-outs.
- New automatic test: every parameter's text is typed back over its whole range and must give the same value.

## NyashkEQ 1.0.0

First release. VST3 for Linux, Windows and macOS.
