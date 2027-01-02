# Modding guide

Mods work in Extended. To try your mod, put it in the [mods folder](../README.md#mods). It is a folder with some of
these files:

```
MyMod/
├── about.txt
├── off.txt
├── CustomAssets/
├── Resource/
├── Lists/
└── UserMaps/
```

| Path | Description |
|---|---|
| `about.txt` | The first line is the name of the mod, the rest is its description |
| `off.txt` | If this file exists, the mod is disabled by default |
| `CustomAssets` | Models, textures and sounds. They are used instead of the files in `Assets` of the original game. Keep the same subfolders as in `Assets` |
| `Resource` | The same for the `Resource` folder of the original game |
| `Lists` | New or changed entries for the lists of the game, such as `RRT_Trains.xml` |
| `UserMaps` | Custom maps that come with the mod |

## Lists

A file in `Lists` has the same name and format as in the original game, but contains only the entries you add or change. To
change an existing entry, its name and the changed fields are enough. Several mods can change the same list.

Supported files include `RRT_Trains.xml`, `RRT_TrainCars.xml`, `RRT_Goods.xml`, `RRT_Industries.xml`, `Audio3DScripts.xml` and
`Names_ENU.xml`.

## Example: a new engine

Put the model (`.kfm`, `.nif`) and its textures (`.dds`) in `CustomAssets`, then add the engine to `Lists/RRT_Trains.xml`:

```xml
<RRTTrains>
  <Train>
    <szName>TAG_NAME_MY_ENGINE</szName>
    <Year>1950</Year>
    <szModel>MyEngine.kfm</szModel>
    <MaxSpeed>12</MaxSpeed>
    <Cost>150000</Cost>
    <MaintenanceCost>3500</MaintenanceCost>
    <!-- the other fields are the same as in RRT_Trains.xml of the game -->
  </Train>
</RRTTrains>
```

The name shown in the game goes in `Lists/Names_ENU.xml`:

```xml
<Names>
  <TextKey><Tag>TAG_NAME_MY_ENGINE</Tag><Text>My Engine</Text><Gender>M</Gender></TextKey>
</Names>
```
