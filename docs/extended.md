# Changes in Extended

Extended includes everything from Classic. It is experimental and less tested.

- Up to 10 AI players
- Improved AI that compares the profit of lines, trains and stations, bids what a thing is worth to it and guards its shares
- Two larger map sizes, with a preview of the map and its cities before the game
- Custom maps
- New passenger, mail and freight cars for most goods, from 1828 on, modelled on photographs of real ones
- Seven colors for the cars of each train (`Customize Train`)
- Options for longer cars and for the original cars
- Experimental: trains of up to 16 cars (*Cars per Train* in the rules)
- [Mod support](../README.md#mods)
- Trains plan their way and wait less for each other
- Difficulty and rules for engines, prices, trains and AI players, with 10 presets (`Customize...` before play, `Ctrl`+`R` in game)
- Changes to a running game: add cash or a rival, grow a city, skip time
- Engine list with filters and estimated profit on the selected route
- Free Camera (`Ctrl`+`F`) that also works while the game runs
- Left-handed camera keys, a keyboard editor and an optional compass
- Larger zoom range

## Display and atmosphere

Open **Options → Graphics**. On macOS, **Display Mode** offers three choices.

- **Windowed** uses a regular resizable window.
- **Fullscreen** opens a native macOS Space. Existing fullscreen settings keep this behavior.
- **Borderless Fullscreen** fills the panel, including the area beside the camera housing.

Choose **Windowed** to return to the previous window. On a Mac, window sizes are in points and
the fullscreen readout is in pixels. Other platforms keep the **Full Screen** checkbox.

**Interface Scale** changes the menus and HUD while keeping the world at full resolution.
The default **100%** keeps the original interface size at every resolution. Choose **Optimized**
to adapt automatically as the window changes, or pick a percentage. Options saved with **Auto**
use **Optimized**. Scales other than 100% are limited to fit the dialogs. **Current scale** shows
the applied percentage. **Water Reflections** needs
Medium or High shader quality.

In **Options → Atmosphere**, choose noon, dawn, sunset, night or a 3, 10 or 30 minute day.
Dynamic Lighting moves the light source with the time of day. Enable shadows in Graphics to see
the shadows move too. **Night Lights**
lights the windows of buildings, stations and passenger cars, the headlights of the engines and the
lamps at the ends of the track after dark. Their light falls on the ground and is mirrored in the water
(**Water Reflections**). Oil lamps give way to electric light from 1880 on. An engine, a building or a
car that a mod brings has no lamps of its own. Uncheck it for a dark night.

**Low Sun** (off by default, needs Dynamic Lighting) lights dawn and sunset by what the sun reaches: walls and ground in its light turn
warm, the shade stays cool, and a morning has some haze far off. Without it one orange color lies over the whole picture.

Choose clear skies, mist, rain, snow or changing weather and adjust the intensity.
The clock and weather pause with play. Their phase belongs to the current session and is excluded from saves.
Loading another save within that session keeps the phase. The effects are cosmetic.
Noon and Clear give the original daytime conditions.

### Optics

Use **Options → Optics** for the following controls. They start off or at the original resolution.

- **Anisotropic Filtering** keeps angled textures sharper, up to 16× where supported.
- **Reflection Resolution** sets the shoreline reflection texture to 512, 1024 or 2048 pixels per side.
- **FXAA** smooths contrast edges in the rendered scene. You can combine it with the hardware
  anti-aliasing setting under Graphics.
- **Depth of Field** focuses on the camera target. **Camera Motion Blur** follows the camera as
  you pan, zoom or rotate. It does not track the speed of individual trains.
- **Distance Fog** fades distant scenery. **Volumetric Lighting** samples the air between the
  camera and visible surfaces, taking height, sunlight and the cloud layer into account.

Move a slider fully left to turn that effect off. For a sharper picture, start with anisotropic
filtering and 1024 reflections. Try Low volumetric lighting before High at full Retina resolution.
The lens effects run before the HUD. They require a readable scene depth buffer.
