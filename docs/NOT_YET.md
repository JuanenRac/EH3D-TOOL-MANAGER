# EH3D-TOOL-MANAGER: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| Every CAM program reading the crib | The milling program reads the table of tools and the stencil program the laser width and the sheets; the others keep their own tool tables | the programs that cut agree on the crib as their source of tools |
| A window and a command to draw and edit the 2D profile of a tool | The profile is kept in the crib and read by the library, but only code can write it; the shape a kind of tool is said to have is not a measure of the tool | a person has measured a tool and a CAM program asks for its profile |
| The file dialog looked at on a screen | The dialog is drawn and its logic is tested, but nobody has seen it on a screen of each system | the window has been looked at on a screen of each system |
| A database for the crib | A JSON file is enough for one shop and one person at a time; the server keeps revisions for the rest | several programs write the crib at the same time |
| Feeds and speeds checked on a machine | The numbers are typical values and nothing here has run on a machine | a person cuts with a tool and gives the result |
| Measuring a tool | The values are typed; nothing reads a real tool | the vision program of the suite measures a tool |
| Sheets, the check and the cutting profile in the window | They are on the command line; the window shows tools only | the window has been looked at on a screen of each system |
| A cutting profile for a laser or a nozzle | The machining database gives a laser point by its nominal power and the crib holds no power for a laser tool | the crib holds the power of a laser tool |
| Putting the profile figures into the calculator | The figures of the database are starting points that nobody tried on a machine, like the typical values of the calculator | a person tries the figures of the database on a machine |
| Replacements and the exchange of tables in the window | They are on the command line; the window only has the boxes of the limits | the window has been looked at on a screen of each system |
| Offsets of the LinuxCNC table | They are measured on each machine and the crib does not hold them | the crib holds a measure of a tool on a machine |
| Tool libraries of CAM programs with formats that are not publicly described | Nothing is taken from the code or the texts of others | a format has a public description |
