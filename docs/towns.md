# Detailed Towns

Option: **Options → Graphics → Detailed Towns** (`grand`), off by default. With it off, towns look as before.

| Part | What it does | Code |
|---|---|---|
| Streets | A pavement along the houses, a kerb, a street between them, a square around the landmark. They need Medium or High shader quality. | `paving.rs`, `scene3d.rs` |
| Trees | Rows before a landmark, trees by the houses, trees and shrubs where the town ends. They are the trees of the map. | `avenues.rs` |
| Chimney smoke | Chimneys are found in the shape of each model. More houses smoke in the evening and in winter. All smoke follows one wind. | `chimneys.rs`, `fx.rs` |
| Lanterns | Lanterns stand in the streets, before landmarks and on the platforms in Europe (stations in America have lamps in their models). There are more of them as the years go on. They shine with Options → Atmosphere → Night Lights. | `lanterns.rs`, `lamps.rs` |
| Larger cities | The houses in the middle of a large city and its landmark are drawn up to about a third taller. | `cities.rs`, `towns.rs` |
| Stations | A footbridge gets longer, by up to six tracks, so that it reaches over all of them. A building with track through it moves to the side if there is room; up to three houses are hidden for that. | `stands.rs` |

All of this is only drawn. Rules, costs and saves do not change. No pictures or models are added.

## Years and regions
`period.rs` decides how the streets are laid. It knows the region by the game's own names of the towns. Maps of mods are Europe or America in general, by the
engines sold there.

S = a source says so, O = our estimate. All colours are estimates: no source gives colours, they follow the kind of stone.

| When | Europe | America |
|---|---|---|
| before 1830 | large towns: stones in the middle, few granite pavements (Berlin from 1824); else earth | ports: rounded cobbles; else earth |
| 1830 to 1875 | broken stone (macadam) outside, set stones and pavements spread from the middle | macadam, granite blocks in the middle of the cities |
| from the 1870s | first asphalt: London 1869, then Berlin in the 1870s (that date is not confirmed) | asphalt: Newark 1870, Washington 1876; brick: Charleston WV 1873, spreads to about 1900 |
| to 1950 | asphalt on main streets, old towns keep stones | asphalt nearly everywhere |

| Region (maps) | Roads | Pavements | Earth, years |
|---|---|---|---|
| Britain (UK) | grey granite setts from Scotland, main streets of London by the 1850s (S) | York stone, buff sandstone (S) | asphalt from 1869 |
| France | sandstone from Fontainebleau, yellowish (S); paving the only surface in Paris until mid-century (S) | grey granite (O) | as Europe |
| Germany | granite set stones (O) | granite slabs from Silesia and Lusatia, Berlin from 1824/25 (S) | as Europe |
| Southeastern Europe (Multiplayer 03) | river stones from 1824, set stones on the main street 1864 to 1872, side streets earth and macadam (S, Bucharest only) | with the set stones 1864 to 1872 (S); colour O | asphalt about 1895 (S, disputed); nothing found on Istanbul and Belgrade |
| US Northeast, Tutorial | granite "Belgian blocks" (S), little brick (O) | bluestone (S, New York) | concrete later (S), years O |
| US Midwest | wood blocks: 37 of Chicago's 61 improved miles in 1871 (S), then brick (S), years O | planks, then concrete (O) | |
| US Northwest | planks in the 1880s, from the 1890s brick and sandstone (S, Seattle), basalt blocks (S, Portland) | planks, then concrete (O) | |
| US Southwest | dirt until the first paved streets of Los Angeles in 1887, granite or asphalt (S; another source says 1880) | planks, then concrete (O) | pale dust (O); Phoenix and Tucson not found |
| Invented maps, maps of mods | Europe or America in general, by the engines sold there | | |

How many lanterns there are is an estimate, from sources on gas light in Berlin (gas on the main streets from 1826, 2,055 lamps in 1847) and nothing certain for
America.

How many chimneys smoke is an estimate too: most from about 1870 to 1930, then fewer with central heating, gas and oil. So is the width of the pavements,
about a fifth of the way between two houses on each side.

Sources: [Britain's historic paving](https://www.designingbuildings.co.uk/wiki/Britain%27s_historic_paving), [Paris, the city](https://www.paris.fr/pages/sur-les-traces-des-paves-parisiens-30446), [Paris, In Situ](https://journals.openedition.org/insitu/50282), [Berliner Mieterverein](https://www.berliner-mieterverein.de/magazin/online/mm0513/berliner-gehwegpflaster-buergersteige-und-pflasterung-051322.htm), [Bucharest](https://www.bucharest.ro/articles/bucharest-and-its-first-paved-street-the-story-of-calea-victoriei-beyond-the-legend-1621), [New York, Historic Districts Council](https://hdc.org/wp-content/uploads/2017/08/HDC_Historic-Streetscape-Study-Lo-Res.pdf), [Forgotten New York](https://forgotten-ny.com/?p=2997), [Chicago, wood blocks](https://en.wikipedia.org/wiki/Nicolson_pavement), [Seattle, stones](https://geologywriter.com/tag/cobblestone/page/2), [Seattle, National Park Service](https://www.nps.gov/parkhistory/online_books/klse/hrs/hrs4a.htm), [Portland](https://www.portland.gov/bps/planning/historic-resources/news/2021/9/17/new-report-offers-strategies-reusing-portlands), [Los Angeles](https://www.pbssocal.org/shows/lost-la/when-l-a-s-most-famous-streets-were-dirt-roads). Read through search summaries, not every page in full.

Sources: [asphalt, industry history](https://www.asphaltmagazine.com/asphalthistory_two/), [US highway administration](https://highways.dot.gov/highway-history/general-highway-history/back-time/building-roads),
[Popular Science 1900](https://en.wikisource.org/wiki/Popular_Science_Monthly/Volume_56/March_1900/Modern_City_Roadways), [Berlin's sidewalks](https://needleberlin.com/2023/11/06/the-story-of-berlins-sidewalks/),
[Berlin pavement stones](https://www.berliner-mieterverein.de/magazin/online/mm0513/berliner-gehwegpflaster-buergersteige-und-pflasterung-051322.htm), [brick streets, West Virginia archives](https://archive.wvculture.org/history/businessandindustry/brickstreet01.html),
[Charleston granite](https://www.ccpl.org/charleston-time-machine/granite-roadways-gilded-age-charleston), [UVM road dating](https://landscape.uvm.edu/landscape_new/dating/roads/urban_and_village_roads.php).
