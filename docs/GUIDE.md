# VOLT 0.15.0 | Windows x64

Run Volt-0.15.0.exe directly. Choose Test pluck to hear a repeating synthesized open string without opening a microphone. Press Stop test when done.

VOLT opens on the amplifier. Select path A, B or C and click a model in the gear browser to load it. Hold Shift while dragging a knob for finer adjustments. In Cabinet, drag the microphone horizontally to change its position on the speaker and vertically to change distance. Use Mics + filters to blend in the second microphone.

## Animals as Leaders inspired rigs

Open **Presets > Artists > AAL** or search for **Abasi**. Each selection replaces the rack, including any external models and IRs. Save a custom rig first. Your input/output trims and Realism settings carry over.

- **Silk Drive** uses Drift 6L6 with a sealed cabinet, close microphones and a short plate. The guitar feeds the head through a light gate.
- **Low String** uses Prism 8, an oversized cabinet and a faster gate for short, controlled stops.
- **Liquid Legato** pairs Atlas Mk with a ribbon blend, delay and plate. Try the neck pickup for connected lines.
- **Thumb Snap** is the lower-gain option for percussive playing and tapped chords.
- **Halo Lead** uses Ecstasy with chorus, stereo repeats and a longer plate tail.

The ten-second comparison plays these rigs in order with the same synthetic open-string pluck for two seconds each. These are original settings inspired by the style.

## Realism

### Definition

Select **Amplifier > Realism** and find **Definition** under Tubes / Power / Speaker. The control affects all three paths. Try a recorded DI in Studio with 0% in A and 62% in B. Match the playback level and listen for the higher notes as you palm mute a lower string.

- At 0% the engine uses the previous response. R1 racks saved before 0.15 start here, including an older restored session. New racks default to 62%. Changing a factory preset preserves the current Realism controls.
- Raising Definition reduces the amount of low end hitting the modeled preamp and restores some weight after distortion. The effect follows gain and the amp's existing bass filtering. Neural and acoustic preamps skip this stage.
- Built-in cabinets also reduce low-mid buildup, soften a midrange dip and let more pick attack through their mic filters. Imported cabinet responses skip that processing.
- If live playing sounds thinner than the same dry take reamped through VOLT, check your interface for direct monitoring. Hearing dry and delayed signals together can change the tone. Compare with direct monitoring off.

Select Amplifier and click Realism below the head. These settings are shared by all three paths and saved in each rack and A/B snapshot. They affect the live guitar, Test pluck and reamped tracks. The recorded DI stays clean. Reset returns to the stock voicing. Warm combo and Tight rhythm are starting points that change the entire Realism panel. Start with low listening volume.

- Original keeps the incoming pickup sound. Single coil, Humbucker, Hot humbucker and P-90 add a model of winding inductance, resistance, pot loading, input impedance and cable capacitance. A smaller input resistance damps the resonant peak. More cable capacitance shifts it lower. This is a virtual circuit applied to an already recorded signal. It cannot change your physical jack or remove the guitar's existing pickup response.
- V1 sits at the input of the oversampled preamp and V2 at its output. Each has a stock setting or an added 12AX7, 12AT7 or 12AU7 stage with its own bias and recovery. Stock keeps the existing amp gain stages. EL34, 6L6, EL84 and KT88 change the power-stage gain, bias and response to supply load. Transformer saturation rounds low-frequency peaks. Sag tracks bass and higher-frequency current demand separately. These are behavioral approximations, not measured tube or hardware captures.
- Tube controls apply to modeled tube heads. Solid-state voices, the acoustic preamp and imported neural heads retain their own responses. Speaker excursion changes low-frequency travel and heat compression. Built-in speaker breakup changes with level and cone travel. External cabinet responses skip the extra breakup modes.
- Component variation offsets the separate channel gain, voicing and bias deterministically. Hiss and mains hum are separate input controls and start off. Choose 50 or 60 Hz. A gate can silence them.
- Auto double tracking uses a second copy feeding the right channel before the amp. It varies timing and pitch continuously around the selected 8 to 34 ms delay. Use headphones or stereo speakers. Check mono compatibility and turn down the amount if the center sounds thin. This simulates a second take using one performance.

### 18-second preview

Volt-0.13.0-Realism.wav uses a synthetic open-string pluck, two seconds per setting. The first six seconds compare Original, Single coil and Humbucker on Glass house. From 6 seconds Brown '78 plays with stock settings, then a 12AX7 and 12AT7 feeding EL34 with heavier sag, then KT88 with a stiffer supply. From 12 seconds Laiho / JVM Solo plays stock, doubled, then doubled with a humbucker and 6L6.

## ASIO routing

Stop audio, open Audio I/O, select a 64-bit driver in Audio driver and choose the input channel. Configure physical inputs and outputs through Driver settings if the driver supports a panel. Close the driver panel before starting audio. Start with Auto. Try 128 or 256 frames when supported. The status shows the actual buffer in frames and milliseconds, which is only one part of total latency. If it crackles, use a larger size. Unsupported sizes fall back to the driver's preference.

VOLT requests 48 kHz and outputs 1 and 2. Live uses one driver for both directions. Check output and Test pluck open outputs only. Studio uses the selected driver for monitoring. Tuner remains on the WASAPI input. Shared WASAPI remains the default. The native x64 implementation supports little-endian 16, 24 and 32-bit integer channels and 32 and 64-bit float channels. Other formats require WASAPI. No ASIO driver is bundled. Driver support varies.

For a silent output integration test set VOLT_TEST_ASIO to the exact installed driver name and run cargo test --release audio::asio::installed_asio -- --nocapture. The host implements the Windows IASIO interface directly. Reference for method order is https://github.com/kxproject/kx-audio-driver/blob/master/asio_sdk/iasiodrv.h

## New sets and webcam expression

Select Presets and then New sets. The eight shortcuts below the list filter the 40 new sounds by family. Artists switches the shortcuts back to the previous collection. All clears the search. There are now 110 presets and 40 heads. The first 20 factory settings have been revised. Earlier saved slots retain their control values. Texas RG now has revised EQ and gain staging so its response also changes on saved rigs.

Try Zeppelin / Small Box for compact combo breakup or Royal Hall for a louder British stack. Hendrix / Wah places Wah before Fuzz and uses a phaser before the amp to approximate a vibe. Tool / Silver AB replaces all three lanes, with German drive on A and a British bass head on B. C is off. Save or use Undo gear swap before making further changes. Other presets change only the selected path. Disable B when returning to a single amp.

Acoustic presets use Wood DI with resonators for the soundhole, body and bridge and bypass the electric cabinet. Gain changes body contribution and input drive. Start with a clean pickup signal. The effect cannot reconstruct the sound of a microphone recording of an acoustic guitar. Gold 45, Jazz 120 and Lab Five cover blues and jazz. The Pantera models boost the mids before clipping, then apply a second contour after distortion. These are digital interpretations with original parameter settings.

### Mouth control

1. Use Hendrix / Wah or Tool / Pitch, or drag Wah or Pitch Lift onto an enabled path. Use Wah, not Auto Wah. Start Live or Test pluck to hear changes.
2. Click Mouth control above the pedal, or Mouth in the top bar. Check the path and the pedal assignments. Both pedals can be controlled together when installed on the same path.
3. Start camera uses the default Windows video camera. Face it alone in even light. If the box is inaccurate, click your lips in the preview and adjust Box. This fixes the region in place so keep your head still. Auto face resumes automatic positioning.
4. With your mouth closed press Lips closed. Open your mouth and press Mouth open. Check the meter, then select Hide and play. Pitch Lift starts at unison and sweeps up one octave. Down reverses the direction to one octave below. Wah sweeps its full range.
5. Cam ON reopens the controls. Stop camera or close the panel to release the camera. Escape also stops audio. Camera control affects live processing without changing saved knob values. Lost tracking returns to manual settings. A recorded wet take includes live movements. Offline export does not replay those movements.

The controller estimates mouth opening from the dark area in a lower-face box. It may need recalibration after lighting or position changes. The fixed box is available if Windows face detection is unavailable. Frames are processed in memory locally and are not saved or sent anywhere by VOLT. The video stream is independent of the guitar input. The camera must be enabled manually each run.

### 0.12 preview

Volt-0.12.0-Sets.wav uses the same simulated open E at two-second intervals.

| Start | First sound | Next sound two seconds later |
| --- | --- | --- |
| 0 s | Zeppelin Small Box | Royal Hall |
| 4 s | Hendrix Fuzz | Wah |
| 8 s | Tool Silver AB | Delay |
| 12 s | Acoustic Spruce | Cedar |
| 16 s | Moore Blues | Jazz Archtop |
| 20 s | Jazz Chorus | BB King Lucille |
| 24 s | Pantera Cowboys | Vulgar |
| 28 s | Pantera Squeal | Clean |

## Earlier artist bank

Open Presets, then click a name at the bottom of the browser. Choose All to clear the filter. Search supports combinations such as Steve Vai Red, Bodom JVM, Chuck, or Misha. Hover over a new preset for its amp, cabinet and effects. The new heads are on pages 2 and 3 under Amps.

The 50 presets from version 0.11 use 20 new preamp designs and the existing tone-stack and power-stage families. All settings are original starting points. Artist names identify the inspiration. An era or album label does not certify the signal path on any specific recording. Some effects use available substitutes, including Hard Clip for DOD-style boost and Jemini-style distortion. Pitch Lift blends a shifted voice in Hydra FX. Presets named after tunings do not retune the guitar.

Save your rig first. Most presets change the selected path and retain its on/off switch, pan and level. The new presets clear the external IR on that path. Requiem ABC replaces all three paths and their external gear. Undo gear swap restores the last rack. If replacing external files stops audio, press Live or Test pluck again. Earlier versions cannot load rigs using the new amp IDs.

- Laiho, 5 presets. Compare Lake Rack and JVM Rhythm with the same guitar. Ice Rack emphasizes the upper mids while Crown JVM adds low-mid weight. Use a bridge humbucker and reduce the boost if the guitar already has an active booster.
- Death, 5 presets. Individual and Symbolic use Hybrid 81. Early Stack explores a more traditional British drive. Try D standard.
- Korn, 6 presets. Requiem ABC blends Titan 150 on A, Iron D on B and Mod JMP on C. Use the three level controls to balance the low end, tight attack and upper mids. These are three simultaneous amps fed from one performance.
- Malmsteen, 4 presets. Try the neck single-coil with Mk II 50, then switch to Concert for chorus, tape echo and plate.
- David Lynch, 5 presets. Creative sound designs inspired by the musician and filmmaker. The Noir Twin is an original dark clean voice. Slow Neon uses tremolo and spring, while Night Radio adds ring modulation and echo.
- Vai, 18 presets. The bank spans Crossroads, Roth, Whitesnake, early rack tones, Bogner, Legacy, Jemini, Synergy, B-MAN and Hydra-inspired effects. It is a selection of public setups. Use both pages in the Vai filter.
- Modern, 7 presets. Vector is inspired by the Invective approach. Prism 8 separates the lows before clipping. Frost DI blends direct pick attack with a clean nonlinear path. Atlas Mk adds a post-drive mid scoop.

### Audio preview

Volt-0.11.0-Artists.wav repeats the same synthetic low E test pluck, two seconds per rig, including all three paths for Korn. It contains no song excerpts.

| Start | Preset |
| --- | --- |
| 0s | Laiho / Ice Lead |
| 2s | Laiho / JVM Rhythm |
| 4s | Death / Symbolic |
| 6s | Korn / Requiem ABC |
| 8s | Yngwie / Rising |
| 10s | Lynch / Big Dream |
| 12s | Vai / Crossroads |
| 14s | Vai / Whitesnake |
| 16s | Vai / Legacy I |
| 18s | Vai / Synergy Blue |
| 20s | Vai / Inviolate |
| 22s | Modern / Vector |
| 24s | Modern / Low F sharp |
| 26s | Modern / Glass Tap |

### Gear references

- [Alexi Laiho on the switch to JVM](https://www.premierguitar.com/artists/interview-children-of-bodoms-alexi-laiho-fast-and-slow)
- [Bodom touring setup](https://www.premierguitar.com/gear/rig-rundown-children-of-bodom)
- [Death recording setup](https://line6.com/tone-templates-diagrams/chuck-schuldiner--individual-thought-patterns.html)
- [Korn studio blend](https://www.guitarworld.com/features/korn-munky-head-requiem)
- [Korn stage rig](https://www.premierguitar.com/gear/rig-rundown-korn)
- [Malmsteen early gear](https://www.vintageguitar.com/39695/fretprints-yngwie-malmsteen/)
- [Malmsteen touring rig](https://www.premierguitar.com/gear/rig-rundown-yngwie-malmsteen)
- [David Lynch on The Big Dream](https://welcometotwinpeaks.com/music/making-of-david-lynch-the-big-dream/)
- [BOSS studio interview with Lynch and John Neff](https://www.johnnydemarco.com/Boss%20User%20Group-Vol5-No1.pdf#page=12)
- [Vai on Crossroads](https://www.vai.com/answers-6/)
- [Vai on the Roth rig](https://www.vai.com/category/news/page/62/)
- [Vai Whitesnake archive](https://www.vai.com/whitesnake-gear/)
- [Vai on Bogner](https://www.guitarguitar.co.uk/news/141009/)
- [Legacy era](https://www.premierguitar.com/rig-rundown-steve-vai)
- [Vai module](https://www.synergyamps.com/shop/modules/vai-signature-preamp-module/)
- [Vai stage rig 2023](https://www.premierguitar.com/videos/rig-rundown/steve-vai-2023)
- [Periphery live](https://www.premierguitar.com/videos/rig-rundown/periphery-2023)
- [Peavey Invective](https://peavey.com/en-int/products/invective-120-guitar-amp-head)

## Output check

Start at low listening volume. Open Audio I/O, select your playback device, and press Check output. This sends two fixed, quiet tones directly to Windows, first left then right. It bypasses the rig and Out control. Mono devices play both in sequence. The status shows how many frames Windows consumed. No system volume or mute settings are changed.

If the tones are silent, check the selected physical output and Windows Volume mixer. If they work, try Test pluck. For a silent rig, check that a path is enabled with Level, Master and Out turned up. If the pluck works but Live is silent, check your Guitar input and channel, the input meter and the gate. The tuner mutes the rig.

The engine runs at 48 kHz. Shared mode preserves supported float device layouts and sends stereo to the front pair on surround outputs. Windows handles sample rate conversion. If the device rejects this format VOLT retries with a standard format.

## Amplifier and speaker response

The modeled power stage now responds to the selected factory speaker load. Overload changes the bias and gain with a short recovery time. Built-in cabinets simulate a 20 cm microphone travel range, fractional arrival delays, and short cabinet reflections. Two mics at different distances can reinforce or cancel some frequencies. Imported IRs bypass these added acoustic paths. Imported neural heads retain their own amplification model.

## Studio

Open Studio at the top right or press F2. Use Back to gear to edit the rig. The browser remains available while Studio is open. Escape stops audio, including the click, and finishes an active take.

### Record a guitar

1. Select the input and output in Audio I/O, start Live and open Studio. For calibration, reset peak, play your strongest chord and click Set trim. This adjusts the digital trim toward -12 dBFS within the available range. If the peak is already clipping, reduce gain at the interface and measure again.
2. Select Backing and clear the short dry loop if one is active. The optional 1 bar button gives a metronome count-in before capture. During the count-in a playing track waits at its current position. Use headphones to prevent acoustic bleed.
3. Press Record take, then Finish take. Stopping Live or closing VOLT normally also finishes the recording. The take limit is 10 minutes. Recordings use about 35 MB per minute for the pair.
4. Open takes shows %LOCALAPPDATA%/VoltAudio/Takes. Each take has a mono -DI.wav before software trim and effects and a stereo -Rig.wav after the rig and output control. Both use 48 kHz, 32-bit float WAV. Neither includes the metronome or direct backing audio. Files use unique timestamped names. The files are finalized on stop, so allow VOLT to finish normally.

### Practice or reamp

Use Open WAV or drop a track while Studio is visible. Dropping WAV files in the gear view still loads cabinet responses. Track playback accepts mono or stereo WAV, PCM 16/24/32 or float32 at 44.1, 48 or 96 kHz, between 10 ms and 10 minutes, up to 256 MiB. Tracks are decoded into memory. For a live jam, start Live before pressing Play. Backing sends stereo audio directly to the output with its own level. Play without Live keeps the guitar input closed.

Click or drag on the waveform to seek. In and Out mark a range, Loop repeats it, Full clears the range and Reset returns to its start. Space toggles playback in Studio. The X beside the filename unloads the track and leaves the original file alone.

Last DI recalls the most recent take from this session. Names ending in -DI.wav select Reamp automatically. Reamp stops live monitoring and sends the file through the rig, averaging stereo sources to mono. Try different presets while looping. Export WAV renders the marked range once through a snapshot of the current rig with a two-second tail. It ignores the click and backing level. Find the new stereo file in Open takes. Live preview fades loop edges briefly to avoid clicks, while export keeps the source endpoints. Long reverbs can extend beyond the export tail.

### Tempo and comparison

Click on starts a metronome. Tap a steady beat or drag the tempo value vertically. Set 30 to 280 BPM, cycle the meter from 1/4 to 8/4, or turn the click volume knob. Sync delay sets the selected path's standard Delay to a quarter note, halving the duration as necessary to fit the pedal's range. Enable the pedal to hear the result.

Store A and Store B remember two complete rigs for the current session. Press F3 or F4 or click the corresponding name to recall a snapshot. Recall preserves the current master output. Changing imported cabinet IRs or neural files stops the engine and requires restarting playback. Save a rig in a numbered slot to keep it between sessions. Studio tracks, markers and A/B snapshots are session-only.

## Copper Bloom NAM

Select Presets, search for Copper Bloom NAM and click Test pluck. The included head is a compact LSTM with its output layer fitted to a simulated drive response using synthetic oscillators and noise. It is an original digital effect. No artist recording or hardware capture was used for training. Run python training/fit.py from the project root with NumPy installed to regenerate src/copper.nam.

Select a path and drag a .nam file onto VOLT to load a different head. The app accepts 48 kHz mono LSTM files with one recurrent layer, 1 to 24 hidden units, standard combined input/recurrent weights and a scalar linear readout, up to 1 MiB. Other architectures including WaveNet are unsupported. Import stops playback. Start Live or Test pluck again. Leave the cabinet enabled for amp-only captures and bypass the cab for captures that include a speaker. Gain scales the input to the network. The tone controls and Master act after the network. Center the six dials for unity input and output with flat EQ. Some models need lower input or output levels.

Click the amp block and switch between the stock and neural heads to compare them with the same pedals. The imported model remains available on that path when you select a stock head. Loading Copper Bloom NAM replaces the imported model and clears any external cabinet IR on that path. Undo gear swap restores the previous rig. Saved .v7 slots embed the imported weights, so share them only if you have permission to redistribute the capture.

## Dual microphones

Click Cab, then Mics + filters. Each path has two independent mic voicings, center-to-edge positions and distance filters. Blend is the percentage of mic B. Try solo A, solo B, then 30% ribbon against a dynamic close to the center. Flip polarity for cancellation experiments. Identical settings with opposite polarity cancel at 50%. Both mics share speaker motion and, if loaded, a single external IR. Position and distance shape frequency response. No propagation delay is added. The comparison WAV uses the same synthesized string with mic A, mic B and a 32% B blend, two seconds each.

## Audio timing

With playback stopped, open Audio I/O and check Low latency WASAPI to request shorter shared-mode device periods. Standard mode is the default. Live displays the accepted input and output period in frames or std when Windows requires standard buffering. This is a device period, not total round-trip latency. Disable the option if playback crackles. Installed ASIO drivers are selectable separately.

## Pitch Lift

For bass, open Presets and search for Octave Bass DI. This routes Pitch Lift into compression and Tilt EQ with the guitar amp and cabinet bypassed. For best tracking, use one string at a time and mute unused strings. Use headphones or speakers with enough low-frequency response to hear 41 Hz.

For other rigs, search Pedals for Pitch Lift or Whammy and drag it onto a slot before distortion. Bass applies -12 semitones at 100% wet. +12 jumps up one octave at the current blend. Drag Sweep vertically for continuous bends and double-click to return to unison. Blend sets the shifted level from dry to fully shifted. Try 45% for guitar and bass together. The footswitch bypasses the effect.

This is an original time-domain pitch effect with a variable delay of roughly 1 to 26 ms in addition to audio interface latency. Chords and percussive playing can have audible modulation. Sweep is an on-screen control. External MIDI expression pedals are not mapped. The comparison WAV uses the same synthesized open string through the DI preset at unison, one octave down, then one octave up, two seconds each.

## Gear browser

Pick a path with A, B or C. Use the Pedals, Amps, Cabs or Presets tab on the right. Search by gear name or family, or scroll through pages. Select a pedal in the bottom row and click a new model in the browser to replace it. Drag a browser pedal onto a pedal slot for precise placement. Each path holds seven unique pedals. Dropping an existing pedal swaps positions. Click its metal switch or right-click its signal-chain icon to bypass. A green dot means enabled. Undo gear swap restores the previous rack after a replacement or reorder. New .v7 saves leave .v6, .v5, .rack and .txt files intact. VOLT loads the newest supported format available for each slot.

The 31 effects include Gate, Compressor, Overdrive, Fuzz, Chorus, Delay, Room, Clean Boost, Treble Boost, Green Drive, Hard Clip, Metal Edge, Octave Fuzz, Tape Heat, Auto Wah, Wah, Phaser, Flanger, Tremolo, Vibrato, Rotary, Auto Pan, Slapback, Tape Echo, Ping Pong, Spring, Plate, Bit Crush, Ring Mod, Tilt EQ and Pitch Lift.

## Brown '79

Search Presets for Brown. Center is for playing through both speakers. Stereo places the guitar to the left with more room and plate ambience, targeting the balance of the supplied 1979 demo. Both load the new Studio 79 4x12 with Sunset Plexi, set path pan, and clear the active external IR on that path to ensure the factory cabinet is heard. If this stops playback, press Live or Test pluck again. The original WAV stays on disk. For the clearest comparison use one active path, a bridge humbucker and the same input trim.

The comparison WAV plays the same simulated open-string exercise in three six-second sections. First Brown '78, then Brown '79 Center, then Brown '79 Stereo. The loudest pluck in each section starts four seconds in. Levels are matched by stereo RMS per section. The reference audio is excluded. These settings approximate a processed recording, without a paired direct guitar take or a captured amp profile.

## Brown '78

Choose Presets and select Brown '78. Try a bridge humbucker, then roll back the guitar volume to hear the breakup change. This preset combines Sunset Plexi with Brit 25 and Plate. It is an original interpretation. The six-second sample uses a synthetic open string at three input strengths and contains no music from the reference.

## Signal flow and mixing

Paths A, B and C receive the same input and run in parallel. Select a letter to edit its gear. The switch on the right turns the path on or off. Only A is active in a new rack. Try Deftones Drive on A, Deftones Clean on B with its level at 35%, and leave C off. Push their pans slightly apart for stereo width. The mixer averages enabled paths to keep peaks under control. Trim and Output are shared.

Each row contains one amp, one cabinet and seven pedals. Drag blocks within that row to change the order. Click to edit a block or right-click to bypass it. The controls below follow the selected row. Choosing a preset changes that row and resets its block order. The amp buttons change just the head. Click Cabinet, then Mics + filters to choose a speaker, modeled microphone response, mic position, distance and high or low cut. The cuts also apply to imported cabinet responses. Analog-style saturation in the drive, fuzz, preamp and power stages runs at 4x oversampling.

Save and Load work on all three paths, including processed IR taps. Loading a rack stops playback. Previous single-path text slots are read when there is no newer .rack file.

## Compare with your own playing

Start Live and click Record DI. Play once and click Finish / loop, or wait eight seconds. VOLT repeats the dry input through the current rack so changes use the same performance. Clear loop returns to live input. The loop stays in RAM only and is discarded when playback stops. Loading a rack or dropping an IR also stops the stream.

## Chromatic tuner

Select your interface in Audio I/O, then click Tuner. This stops live playback and captures the selected channel without sending audio to the speakers. Play one open string at a time and mute other strings. The indicator turns green within 3 cents. Adjust A4 between 420 and 460 Hz if needed. Click Live to return to the amp or Stop tuner to release the input. Hardware direct monitoring is independent.

## Amp comparison

Open Presets and search for the artist. Deftones Clean uses Haze Glass with stereo modulation, echoes and a long room decay. Deftones Drive uses Haze 34 with a rack-style preamp, a sealed cabinet and a shorter room. Polyphia Clean blends the Silk DI amp with a parallel bright direct path for pick detail. Polyphia Lead uses Silk Lead, lighter compression and delay for sustained, articulate distortion. These are original interpretations, without captured artist profiles.

Switch with the preset buttons to hear the full effect chain. If you have an external cabinet IR loaded it will override the factory cabinets.

The previous presets are also available. Dime / Pantera draws on Randall solid-state clipping and scooped mids. Brown '78 uses a bright British Super Lead style preamp with supply sag. Mesa wall pairs a Rectifier-style head with an oversized cabinet. Modern 51 and Lead 5150 use cascaded gain and upper-mid emphasis. Drop attack cuts bass before distortion for clearer low strings. The head selector changes just the amplifier, retaining pedals and cabinet.

## Cabinet WAV files

Drag your cabinet impulse response onto the window. Playback stops. Click Test pluck or Live to resume. The IR replaces the modeled cabinet on the selected path across presets except the two Brown '79 settings and Copper Bloom NAM and is stored with saved racks. Click Remove WAV IR to restore built-in cabinets. Accepts conventional RIFF WAV files up to 8 MiB, PCM 16/24/32 or float32 at 44.1/48/96 kHz. Uses the first channel, removes initial silence and keeps up to 2048 samples at 48 kHz. Use 48 kHz for best fidelity. IR tone rolls off highs.

## Plug in
1. Connect the guitar to the instrument input on your interface. Use wired headphones on the same interface and turn the volume down. Disable direct monitoring if you hear a second dry guitar.
2. Select Audio I/O, choose that input and output and the channel your cable uses, then close the panel. Start with channel 1 for mono. Windows must permit desktop apps to use the microphone.
3. Choose Live and play. Set hardware gain so the input meter stays below the orange end. Use Trim for digital input gain and Output for listening volume. Press Stop live before changing devices. If you hear feedback, stop playback.
4. For the lowest latency available here use the same device for both streams, set to 48 kHz. Bluetooth and separate devices can introduce delay or dropouts. WASAPI and compatible installed ASIO drivers are available. There is no plugin host.

## Shape the rig
Click Amplifier to edit the head, or Cabinet to choose a speaker. Mic edge rolls off treble. Gain drives the preamp, Master drives the power stage. Dry skips the rig while keeping trim, output and peak protection. Drag knobs vertically, scroll or double click to center.
By default the first four pedals precede the amplifier and the rest follow the cabinet. Engage Room for the stereo reflections and diffusion controls. Delay spans 100 to 725 ms. Factory presets preserve trim and output. Select a slot number before Save or Load. Save replaces the selected slot. While playing, Load retains current output. Settings are plain text in %LOCALAPPDATA%/VoltAudio. The last tone reloads on normal exit. Audio always starts off. Device IDs, input channel and latency mode are saved locally on normal exit. Missing devices revert to the system default.

## Source
Build on Windows x64 with stable Rust MSVC using cargo build --release --locked. Run cargo test --release -- --nocapture --test-threads=1 to check the DSP and default Windows output. The endpoint test plays silence and requires an active default output. Models are original approximations using nonlinear stages, resonators and a feedback delay network. No measured hardware profiles or sampled cabinet responses are included.
