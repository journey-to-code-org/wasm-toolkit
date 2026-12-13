# The engine and its packs

The C game in `games/shootout` has its cars, rooms and rules written into the code. The engine in
`engine/` is the other way round: a Rust program that knows how to show a room, stand a car in it
and act on what you pick, and nothing about which room or which car. Those come from a **content
pack**, one file, made from a folder of JSON and PNGs.

    make engine          # web/engine.wasm and web/default.pack
    make test-engine     # the Rust tests, then a play-through of the default pack
    make serve           # then open http://localhost:8080/engine.html
                         # another pack: engine.html?pack=mine.pack

`python3 tools/bundle.py engine` then writes `build/engine.html`: the engine, its page and the
default pack in one file, to open from disk or put anywhere a single page can go. On a phone the
page lays buttons over the picture, and only the ones in use: Back in the menus, left, right, gas
and brake in town, the two shifts, gas, the wheel and the clutch on the strip. Tapping the picture is Enter.

Needs Rust with the wasm target (`rustup target add wasm32-unknown-unknown`), and Python with
Pillow and numpy for the pack tool.

## What is in the engine so far

All five steps are in the engine. The engine plays a season out of a pack:

- **Places**: a picture or backdrop, your car standing in it, spots to pick, and buttons.
- **The season**: so many days of so many hours. Reading the paper is an hour, bolting a part on
  or off is an hour, a race is two, a pass alone is one. It ends when the days run out, when you
  have no car and no way to buy one, or when you beat the one to beat.
- **The paper**: three cars a day picked from the pack's cars, in differing paint and health,
  and every part in the pack. A car's price can be haggled over: "Haggle" in the corner of
  its ad asks for five per cent more off. Every seller has a floor between five and twenty-five
  per cent that they do not tell you; ask past it and they hang up, and the car is gone.
- **Under the hood**: a picture of the engine bay with the parts as places on it. A part is
  held by four bolts: undo them, lift it off, pick another up off the floor, set it down, and do
  the bolts up. A car with something off or loose will not race.
- **Engines that break**: held flat against the redline in gear for a second and a half, an
  engine lets go. The race is lost, and it runs badly until it is rebuilt, which costs money and
  four hours.
- **The bench**: the shelf of spare parts, which are sold from here. For a car with no hood in
  the pack, or a slot its hood does not show, parts go on and off here with one pick. A part
  that goes under the hood takes you there holding it: where it goes blinks, and so do the
  bolts to undo, then the bolts to do up once it is in.
- **Parts in the paper**: with a car in the bay, only what fits it, grouped by where on the car
  it goes (a button for each group across the top), each with its slot and, pointed at, what
  it does. Bought from the garage, FIT PARTS goes straight to the bench. The
  default garage has Parts and Hood buttons as well as its spots.
- **The yard**: up to sixteen cars; bring one into the bay or sell it to the dealer.
- **Rivals**: they pull in one at a time, in the pack's order. Race for kicks, for money up to
  what each will take, or for cars. Beating one for money or better brings out the next.
- **The shootout**: every so many days there is a knockout on the strip. It costs to enter,
  once a day; each round is someone a rung quicker than the last, starting a rung under where
  you stand; lose a round and you are out, win them all and the purse is yours. It does not move
  you up the ladder.
- **The strip**: the quarter mile from the seat, for a car with a cockpit in the pack: the
  cabin is the pack's painting, with live needles, the gear in the gate and the wheel, and the
  road is drawn in depth beyond the glass. A car with no cockpit is raced from the side. The
  car's torque curve, gears, weight, grip and turbo are the pack's; the parts fitted change them.
- **How a pass feels**: every change up is graded against where the next gear pulls harder
  than this one (the torque and the turbo, worked out for the car as it stands): PERFECT, GOOD,
  EARLY or LATE, called out big for a moment, with the launch and the reaction time called out
  off the line. The timeslip counts the perfect shifts and says by how much it was won or lost.
  The best clean pass in each car is kept with the game, shown while staged, and a new one is
  called out on the slip. From the seat the view shakes off the line, widens with speed, and the
  strip has distance boards and a chequered gantry at the finish.
- **Screens with no picture**: a pack with no title picture gets a street at night with the
  start car on it and the pack's name in chrome; a place with no picture is drawn as a room or
  out of doors in its backdrop colour, with lamps that light after dark. Words on the town's
  windshield keep clear of the gauges and the map.
- **The town**: a map of blocks and streets, driven from the seat, over hills if the map has
  them, with mountains along the horizon and trees on the open ground. Buildings are what the map
  says they are; other cars are about. A map in the corner shows the blocks, where there is to
  go in gold, and you; every place to go has a sign on a pole on its roof and its name written
  over it in the windshield. When it rains the wipers go. A hill slows the car going up it and hurries it going down.
  A town can have police at its corners and a limit: pass one more than ten over and he is
  behind you until you stop for the ticket; he is not to be lost in town, and running for
  twenty-five seconds doubles it. A radar detector puts them on the corner map.
  Pull up beside somewhere, press Enter, and you are in it, an hour later.
- **Roads**: out of town there are roads between two places: two lanes that bend and climb,
  through trees, cuttings and along drops, with cars coming the other way and police parked
  beside them. Pass one well over the limit and he comes after you: stop and it is a ticket, or
  keep your foot in it and lose him. A bend taken too fast throws the car wide, and what is beside
  the road decides what that costs. A road takes hours off the day and gas out of the tank.
  Rivals can be raced down one as well as on the strip.
- **Under the hood on the build sheet**: on a car with a build sheet, what it came with under
  the hood (airbox, manifold, turbo, intercooler) are real parts: they come off onto the shelf,
  have a condition, and sell. A turbo sells best with its manifold and O2 housing.
- **A shared world**: whenever the game is open and the page can reach the meet, you are in the
  world with everyone else playing (sixteen at a time). Each game says a few times a second where
  its car is, and draws the others: their cars and names on the streets of a town, on the roads
  (with how far ahead or behind, or coming the other way), dots on the town map, and who else is
  in a place. Pull up beside someone (slowly, in town or on a road) and Enter dares them: down the
  road you are both on, or the strip. A dare can come to you anywhere you are not already racing:
  Enter takes it, Escape turns it down. Other people's cars are ghosts unless you make them solid
  with the `ghosts` action (the default pack has it at the lot); then hitting one is a knock like
  any other. If the meet cannot be reached the game plays alone and tries again every half minute.
- **Sound**: the page makes the car's sound itself from what the engine says each tick: an
  engine note at the firing rate of its cylinders that opens up under load, intake roar, turbo
  whistle as it spools and the blow-off valve when the throttle shuts on boost, tires squealing
  at their limit or under hard braking, the wind, and a siren behind you. Parts change it: a big
  exhaust is louder and deeper, a header raspier, an open filter roars, a big turbo whistles and
  blows off harder, nitrous hisses, and no exhaust at all is loud. M mutes it all. A page
  without this (or an older one) still gets the beeps.
- **The clutch**: in a car with a manual transmission there is no launch limiter on the strip: the revs
  go where your foot puts them. Hold Down for the clutch, Space for first, feather the gas to hold
  the revs in the green band on the screen (the car's `launch` speed, give or take 600), and let
  the clutch out on the green. Well under the band it bogs; over it the tires spin for a while
  (slower, and pulling harder to the side) and the clutch wears a point for every 150 revs over.
  Space on the green without the clutch still drops it in from wherever the revs are. An
  automatic sits against its converter at its launch speed, as before. On a phone, Clutch is the
  button where Brake is in town.
  A race down a road starts the same way: through the countdown the gas revs it, Down held at GO
  keeps the clutch in until you let it out, and the band, the bog, the wheelspin (pulling to the
  side) and the wear on the clutch are as on the strip. Driving a road on your own starts as
  always.
- **Suspension on the strip**: good suspension puts the power down a little better off the line
  (a quarter of what it does for handling) and tired dampers a little worse. Coilovers can be set
  up at the garage: stiffer for the strip hooks harder off the line and takes bends worse; softer
  for the road the other way. The rollers' pass uses it.
- **Torque steer**: on the strip a car has to be kept in its lane with the wheel (left and
  right). A front-wheel-drive car pulls hard to one side off the line and in the low gears, an
  all-wheel-drive one less, a rear-driven one only with its tires spinning; which side is the
  same for a car all day. Over the center line or into the wall is a disqualification, and the
  wall is a dent. On a road the power drags it across the lane the same way. A marker at the top
  of the screen shows where the car is in its lane.
- **Brakes and suspension**: better brakes stop shorter and better suspension takes bends
  faster, on roads and in town; worn ones do less, and the rain makes both worse.
- **A tune after the work**: change cams, a head, a turbo, a manifold, the pump or the computer,
  and the car runs on a tune made for what was there before: down on power until it is tuned.
  Your own laptop at the rollers does it; or the shop does, on the factory map, for a fee.
- **Getting rid of a car**: one with a build sheet can go three ways from the yard. The dealer
  takes it whole if it runs; a shell good enough to sell (body no worse than 70) goes for the
  shell, with every part stripped onto the shelf first, in a day's work (eight hours); or the scrapyard takes it
  as it stands, for $50 and a little for each part still on it. Any car can also just sit.
- **Wear**: parts a pack says wear do, with every pass and every kilometer. A tired one costs
  power, a note says when one will not last, and one that wears out stops the car. A battery
  runs down with the lamps left on overnight, or sitting in the yard, and charges as you drive.
- **A can of gas**: a car with too little in it to leave home is not stuck: trying to drive
  off walks you to the pump with a can instead, a gallon for two dollars and an hour.
- **Gas**: every car has a tank. Cruising burns it, a pass down the strip burns half a gallon,
  and a dollar buys three gallons wherever the pack puts a pump. Run dry in town and you walk.
- **The meet**: other people, to race. Whoever opens it is in a room with everyone else who
  has; pick someone, dare them for kicks or money, and run it side by side from the seat. Each
  engine runs its own car, so the throttle and shifts are as sharp as alone; the tree comes down
  when both have staged, and the winner is worked out from the two timeslips. It needs a server
  to hold the room: see [The meet](#the-meet).
- **Space shifts**: on the strip the space bar stages the car and, once the tree is coming
  down, is the next gear, as it was in Street Rod. E still shifts up and Q down. Everywhere else
  Space picks, as Enter does.
- **Rain**: some days it rains, the same days in every game of a pack, and the paper says
  what tomorrow will do. A wet strip has a fifth less grip, a wet bend throws the car a third
  further, rivals are a little slower down a wet road, and it is drawn falling.
- **Day and night**: the last third of each day is dusk and then dark, on the road and in town:
  the sky goes, places marked as out of doors darken, the country beyond the lamps is dim, other cars are their lights, and the dash
  is lit if the cockpit has a night picture.
- **Cars sold as they stand**: the paper's AS IS page has two cars a day that do not run.
  Each has one to three things wrong, parts missing, and sometimes something better than stock
  still on it. The ad is mostly true: it says what is wrong, but not everything that went with
  it, now and then leaves a second fault out, and now and then the seller thinks it is worse
  than it is. Each is somewhere, and costs so much to bring home. It can be haggled over. Bought,
  it stands in the yard to be mended with parts from the paper, stripped for the shelf, or sold:
  the dealer pays for the shell and for what is still on it, and a shell too far gone is scrap.
- **A car is its parts**: a car with a build sheet is made of real parts, slot by slot:
  manifolds, coils, cams, valves, head, block, driveline, brakes, rims, tank, pump, computer,
  seats. Each is in a state of its own, from new to done for, which goes with it to the shelf
  and to whoever buys it. Any can come off at the bench; a slot the car needs with nothing in it,
  or a part that is done for, and it will not run. Some parts want others: a bigger turbo wants
  the manifold, housing and pump that suit it, four-bolt axles want the four-bolt diff, and a
  laptop wants a computer that can be tuned.
- **The clutch slips**: make more torque than the clutch holds and the extra never reaches
  the wheels, on the strip, the road or the rollers, where the sheet says it is slipping. Each
  launch like that wears it, a worn clutch holds less still, and in the end it is done for. A
  slipping clutch spares the axles behind it; a clutch that holds passes the trouble on to them.
- **The driveline breaks**: each part of it holds so much torque. Make more, and on a launch
  the weakest lets go, sooner the more it is over. Fit a stronger one and the next weakest is next.
- **Wear and damage**: every knock on the road or in town marks the body, which shows as
  scuffs on the car, takes a little off its top speed and up to half off what it is worth, until
  it is straightened. Tires wear with every launch and every mile, and worn ones have up to three
  tenths less grip, until a new set goes on. The rollers' sheet says how both stand.
- **Nitrous**: a kit is a part and a bottle. The bottle is filled where the pack says, lasts
  seconds, and is more power while the button is held.
- **The rollers**: somewhere to take the car. Pick the four rings in the floor to strap it
  down, then hold the gas from fifteen hundred to the redline and let off: the curve is drawn on
  the wall as it is made. Held on the limiter there, it lets go as it would on the strip. Then
  the sheet: power and torque against the car as it left the factory, with what it weighs, what
  it should run the quarter in, how fast it is on a road, and what it is worth.
- **The laptop**: with a laptop and a cable on the car, the sheet has a laptop to open. Down
  its left is the log of the last pull, a line for every five hundred revs: boost, air to fuel,
  timing, and knock, in red where it knocked. Down its right are boost, fuel and timing, each a
  step at a time. Timing and boost make power and make knock; fuel cools it, and too much or too
  little costs power. Knock costs power too, because the computer pulls timing, and every pull or
  race with the engine knocking takes some of its health. The tune stays with the car.
- **Transmissions**: a car is a manual or an automatic. An automatic leaves a moment after the
  green and shifts itself. A manual is shifted by hand, on the strip and now on the road as
  well: there each gear runs out at the redline, Space or E is the next one and Q the one before.
- **People**: whoever you are up against can stand by their car, and a place can have a crowd.
- **The record**: races won and lost are counted, and the calendar says so.
- **Being shown round**: a new game outlines everything in a place that can be picked and
  the picture does not mark; H (or ?, or the ? button on a phone) turns the outlines on and off.
  Starting over when a game is kept takes E twice. On the road and in town the speed is written
  up, and what the keys are is said as you set out.
- **Saving**: the game is kept in the browser as you go, and the title offers to carry on.

Everything the C game did is now in the engine, except its 3D car models: other cars in town
are plain boxes, and a car ahead on the strip is a picture of its back.

## The workshop

`make engine && make serve`, then open http://localhost:8080/workshop.html. It opens the default
pack, or any `.pack` you give it, and edits it in the browser. The game beside the forms is the
engine itself, drawing the pack as it stands; if the engine would refuse the pack, it says why
there. **Save the pack** downloads it, **Play it** opens the game on it in another tab, and work
in progress is kept in the browser between visits.

Everything a pack can hold can be set here: a test in the build reads the engine's own list of
what a pack is made of and fails if the workshop has no place for any of it.

**Cutting pictures out of a sheet.** Wherever a picture can be dropped there is also "Or cut one
out of a sheet". Open a sheet of sprites, drag a box round the one you want, and it is cut out,
its background taken away, trimmed, and used as if you had dropped it. The background is
whatever runs round the edge of the box, a flat color or the two grays of a checkerboard, and
it is taken from the edges inwards, so the same color inside the picture stays. A slider says
how alike a color has to be to count; at 0 nothing is taken away. The sheet stays open for the
next cut.

**Cars**
- Drop in the car's picture from the side, nose to the right. Any PNG will do; one wider than
  the screen is scaled down, and you choose how wide it stands in the game.
- A PNG with a clear background is best. For one saved on a plain color, tick the box and the
  corner's color is made clear.
- The red line is where the tires touch. It starts under the lowest pixel; drag it up if the
  picture has a shadow under the car.
- Click the bodywork in the picture and everything of about that color becomes the paint; the
  car can then be shown in any of the 31 colors. Bright highlights that are nearly white are
  left as they are.
- A second picture, the same size, is the car with its headlamps on.
- Its price in the paper, and under "What makes it go" its torque curve, gears, weight, grip
  and turbo.
- From the seat: drop in the cabin painting, its night version, the hood, the steering wheel
  and the car from behind, and say where the dials, shift light and gear gate are. While that
  section is open, the game beside it is seen from the seat.
- Under its hood: drop in a photo of the engine bay as the car came. Add a place for each part
  that comes off: one for each slot the pack's parts name, and any of your own. For each, set
  how many bolts hold it (1 to 8) and what the stock part is called, drag its box to where the
  part is, and drag each bolt to where it really is.

**Rooms**
- A room is a picture (320 by 200) or a plain color. Tick whether your car stands in it and
  whether rivals pull in, and drag the two crosses to where their tires meet the floor.
- The things to pick are boxes on the picture: add one, drag it, size it by its corner, and say
  what it is called and what picking it does. A box can be drawn as a button.
- People standing about: drop or cut a picture, say how tall it is made, and place it by its
  left edge and its feet.

**Maps**
- A map is painted from above: pick a kind of block and click or drag over the grid. Set how
  many blocks across and down it is.
- Each kind of block has a color and a height, or is open ground, and can lead to a room, with
  the name it goes by on the list in the windshield.
- The game beside it shows the map from the seat, beside the first place there is to go.
- A room gets a way onto a map from the Rooms tab: a thing to pick that goes "out for a drive".
- A kind of block can be the way onto a road in place of leading to a room.

**Roads**
- A road has a name, two ends (a room, or the streets of a map), a speed limit, what a ticket
  costs, how many other cars and police are on it, and how many hours the trip takes.
- It is built as a list of stretches: a length, a bend, a climb and what is on each side. The
  road is drawn from above as you type, with how high it runs under it, and the engine shows it
  from the seat at the start of whichever stretch you pick with "Look from here".
- Pointing an end at a map makes a kind of block for it there, to be put down under Maps. At a
  room, add something to pick that "Takes a road out of town".

**Parts**: name, slot, price, what the ad says, how much torque it adds or the turbo it is,
which cars it fits, and a picture of how it looks bolted on under the hood. A part can also have a picture of how it
looks on the car from the side.

**Rivals**: in order, each with a car, a picture of them if you have one, a paint, a quarter-mile time, the most they will bet and
whether they race for cars. The last can be the one to beat.

**The game**: the pack's name, the money and car you start with, where you start, how long the
season is, and what can be bet.

**Kept somewhere with players.** Whoever serves the workshop can put a `host.js` beside it and
open it as `workshop.html?host`. The host's default export says where the game's files are and
may take a finished pack:

```js
export default {
  base: "/wasm/shootout/",              // where engine.wasm, default.pack and engine.html are
  publishLabel: "Publish to the parlor",
  async publish(bytes) { /* send the pack; throw new Error("why not") if it cannot be done */ },
};
```

With a host, the workshop starts from the pack being played now and shows a Publish button.

The workshop has no tests of its own in CI; `web/pack.js`, which reads and writes the packs, has.

## A pack folder

    content/default/
      pack.json
      garage.png
      car.png
      car-lamps.png

`tools/pack.py content/default web/default.pack` matches each PNG to the 1,024 colors, stores it
run-length as `<name>.pic`, and puts everything in one file. PNGs may be any size up to 320x240;
transparent pixels stay clear.

The screen is 640 by 480 dots, laid out as 320 by 240 places of two dots each way. Every position
in a pack (spots, dials, where a car stands, picture sizes) is in places, so a pack made for the
320 by 240 screen plays the same. What the engine draws from shapes (roads, buildings, scenery,
lines, needles and letters) is drawn in dots, and so is finer. A picture is a dot to a place
unless it is painted fine: name it `<name>@2x.png`, twice the size each way (up to 640x480, even
each way), and it goes in as `<name>.pic` standing the same size with every dot shown. The
workshop keeps a dropped picture fine on its own when the file has the dots for it.

## Photos

`tools/pixelate.py` turns a photo, or any picture, into a PNG that the engine draws exactly as
the PNG looks: cut to shape, brought down to size and matched to the 1,024 colors.

    tools/pixelate.py bay.jpg --as bay                  # 320 x 176, for under a hood
    tools/pixelate.py garage.jpg --as room --pop 1.2    # 320 x 200, with more punch
    tools/pixelate.py filter.jpg --size 42x52           # a part, the size of its place
    tools/pixelate.py car.png --as car --width 244      # a car; its background must be clear

`--as` is one of bay, room, cockpit, car, rear, wheel. `--fit cover` (the default) fills the
shape and cuts what hangs over, keeping the `--focus` part; `contain` keeps all of it. `--dither`
sets how much the colors are stippled, `--sharpen` crispens a shrunken photo, and `--big 3`
saves a blown-up copy to look at. A picture it has made goes into a pack untouched, by
`tools/pack.py` or by the workshop. The workshop does the same conversion itself for anything
dropped into it, so the script is for doing many, or for seeing the result first.

## pack.json

```json
{
  "name": "Road to the Shootout",
  "start": { "cash": 750, "place": "garage", "car": "umbra" },
  "cars": {
    "umbra": {
      "name": "1990 Kagami Umbra Turbo",
      "side": "car.pic",
      "side_lamps": "car-lamps.pic",
      "ground": 74,
      "paint": "BLUE",
      "paint_ramps": { "mid": "BLUE", "dark": "NAVY", "light": "SKY", "glint": "CYAN" }
    }
  },
  "places": {
    "garage": {
      "title": "Your garage",
      "picture": "garage.pic",
      "car_at": [40, 182],
      "spots": [
        { "rect": [232, 14, 84, 108], "label": "Hit the street", "do": "go:lot" },
        { "rect": [256, 134, 28, 26], "label": "The headlamps", "do": "lamps", "needs_car": true }
      ]
    }
  }
}
```

- **start**: the cash, place and car a new game begins with. `car` may be left out, and then
  the first thing to do is buy one.
- **cars**: `side` is the car from the side. `side_lamps` is the same picture with the lamps on,
  if there is one. `ground` is the row of the picture the tires stand on. `paint_ramps` names the
  color ramps the picture was painted in, and `paint` the ramp the body is shown in, so one
  picture serves every color.
- **places**: `picture` fills the top 200 rows; without one, `backdrop` names a ramp to fade.
  `car_at` is where the car stands: x of the picture's left edge, y of the floor under its tires.
- **spots**: `rect` is x, y, width, height. `needs_car` hides the spot when you have no car.
  An empty `do` only shows the label. Otherwise `do` is one of:

  | do | what happens |
  |---|---|
  | `go:<place>` | walk to that place |
  | `say:<words>` | show the words in the panel |
  | `lamps` | work the car's headlamps |

  | `calendar` | say what day it is and how many hours are left |
  | `paper` | open the paper |
  | `parts` | open the bench |
  | `hood` | open the hood of the car in the bay |
  | `yard` | open the yard |
  | `race` | race whoever has pulled in (the place needs `rival_at`) |
  | `next` | wave them on and see who else is about |
  | `solo` | a pass down the strip alone |
  | `drive:<map>` | out onto that map, beside the block that leads back here |
  | `road:<road>` | onto that road, from whichever of its ends this place is |
  | `roadrace:<road>` | race whoever has pulled in down that road, for a bet |
  | `pokerrun:<road>` | a poker run down that road and back to here |
  | `gas` | fill the tank, a dollar for three gallons |
  | `online` | the meet: race other people |
  | `rebuild` | have the engine of the car in the bay rebuilt |
  | `paint` | a respray: pick one of the pack's paints |
  | `setup` | set the adjustable suspension of the car in the bay: round from even, to stiff for the strip, to soft for the road; an hour |
  | `ghosts` | other players' cars in the shared world: switch between driving through them and hitting them |
  | `tuneup` | the shop tunes the car in the bay on its factory map, for the pack's `tuneup` cost and hours |
  | `shootout` | enter the shootout, on a day it is held |
  | `charge` | put the battery of the car in the bay on the charger: 5 dollars, two hours |
  | `bodywork` | straighten the body of the car in the bay: 20 dollars and 4 for each point of damage |
  | `tires` | a new set of tires, 80 dollars |
  | `sleep` | bed: the rest of today is gone and it is morning |
  | `nitrous` | fill the bottle of the nitrous kit on the car in the bay |
  | `dyno` | the rollers: strap the car down, make a pull, read the sheet, open the laptop |

  A spot with `"button": "Race"` is drawn as a button with that word on it, for a place whose
  picture does not show the thing itself.
- **places** may also have `rival_at`, like `car_at`: where whoever you are up against stands.
  `"outdoors": true` makes it get dark there late in the day, as it does on the road.
  `"people": [ { "picture": "crowd.pic", "at": [140, 182] } ]` stands pictures in the place,
  behind the cars: `at` is the left edge and where the feet are. Twelve at most.

Ramp names: see `RAMPS` in `engine/src/gfx.rs`.

### The season, cars that go, parts and rivals

```json
{
  "season": { "days": 90, "hours_per_day": 12 },
  "bets": [10, 25, 50, 100],
  "paints": ["BLUE", "RED", "GOLD"],
  "cars": {
    "umbra-base": {
      "name": "1990 Kagami Umbra", "side": "car.pic", "ground": 74,
      "price": 420,
      "drive": {
        "torque": [[800, 70], [2000, 100], [4000, 125], [6800, 95]],
        "gears": [3.36, 1.95, 1.29, 0.94, 0.76], "final": 4.3,
        "redline": 6800, "launch": 4500, "weight_lb": 2700, "grip": 9,
        "boost": null
      }
    }
  },
  "parts": {
    "header": { "name": "Tubular header", "slot": "Exhaust", "price": 420, "pitch": "Lets it all out", "torque": 6 },
    "big-turbo": { "name": "Big turbo", "slot": "Turbo", "price": 900, "pitch": "27 psi. Hits late",
                   "boost": { "from": 3000, "psi": 27, "lag": 10 } }
  },
  "rivals": [
    { "name": "Skeeter", "says": "My mama's car. Don't scratch it.", "car": "umbra-base", "paint": "TAN", "et": 19.4, "limit": 25 },
    { "name": "The King", "says": "Pink slips. Nothing else.", "car": "umbra", "paint": "GOLD", "et": 11.9, "king": true }
  ]
}
```

- **cars**: `price` is what one in fair shape costs; a car with no price never comes up in the
  paper. `drive` is what makes it go: `torque` is pound-feet at the wheels at each engine speed,
  at full boost if it has a turbo; `boost` is the turbo (`from` the rpm it wakes at, `psi`, and
  `lag`, bigger being lazier) or `null`. A car with no `drive` gets a two-liter turbo four.
  Two cars may share a picture.
- **cars** may have a `hood`: the engine bay, 320x176 (or 640x352, kept fine), as the car came,
  and the places on it where parts sit.

  ```json
  "hood": { "picture": "bay.pic", "slots": {
    "Turbo": [138, 128, 28, 30],
    "Intake": { "rect": [56, 98, 42, 52], "bolts": 2, "stock": "Stock airbox" },
    "Battery": { "rect": [250, 40, 40, 40], "bolts": [[240, 30], [284, 45], [270, 74]] }
  } }
  ```

  A place is its box (x, y, width, height), which has a bolt at each corner; or the box with a
  number of `bolts`, one to eight, laid out for you; or the box with where each bolt is. `stock`
  is what the part the car came with is called. `"behind": "Air filter"` says the part there
  cannot be lifted until the air filter is off, and the air filter cannot go back until it is on. A place need not match any part in the paper:
  it is then just a stock part that comes off and goes back on, and the car will not run
  without it. Split things as finely as you like: an air filter and an intake pipe can be two
  places, each with its own parts. The floor shows eight loose parts at a time, what fits an empty place first; with more, the last chip turns to the next seven.

  A place can be a shape in place of a box: `"poly": [[x, y], ...]`, its corners in order, up to
  160 of them. A point is on it if a line from it crosses the outline an odd number of times,
  so a tire is drawn round its outside, in along a cut, and round its inside backwards: a ring.
  Two shapes joined out and back along one line are one place (both front axles). Bolts on a
  shape are best given where they are; `"bolts": 0` is a part held by nothing, as a tire is.
  `"covered": true` with `behind` says the picture does not show it at all: it cannot be seen
  or picked until what it is behind is off, and is then drawn plain, with its name (cams under
  the valve cover, the fuel pump under the trunk's access cover).
- **cars** may have `areas`: other places on the car worked on as under the hood is, each with
  an `id`, a `title`, a `picture` and `slots` as a hood has. The default cars have the trunk
  (`trunk`), underneath on the lift (`under`), a front wheel (`wheels`) and the inside
  (`inside`). Under the hood and the areas are tabs across the top of the work, and a slot is
  in at most one of them; one in none of them is done at the bench. `work` opens the first,
  and `work:<id>` one of them; the bench sends a part to where it goes, held. The default cars
  also have the engine out on a stand (`engine`): head, pistons, crank behind the oil pan, and
  the block, which comes out last. Work there is counted in minutes: three a bolt, ten to lift a
  part off or set one in, and every whole hour of it is spent; a swap at the bench is an hour.
  What is in the way is said before what is still bolted.

  `tools/stand_ins.py` draws the default pack's pictures of the trunk, the underside, the wheel,
  the inside and the engine stand, and prints where each part is on them. They are stand-ins: drop a photo on
  one in the workshop and move the shapes to where the parts are on it.
- **cars** may have a `cockpit`, the view from the seat, and a `rear`, the car from behind for
  when it is ahead of you:

  ```json
  "cockpit": {
    "picture": "cockpit.pic", "night": "cockpit-night.pic", "hood": "hood.pic", "view_h": 136,
    "tach": { "at": [95, 170], "r": 17, "max": 9000 },
    "speedo": { "at": [145, 170], "r": 17, "max": 160 },
    "boost": { "at": [27, 96], "r": 9, "max": 30 },
    "minis": [{ "at": [120, 151], "r": 4, "value": 46 }],
    "shift_light": [120, 170], "gear_gate": [286, 224],
    "wheel": { "picture": "wheel.pic", "night": "wheel-night.pic", "at": [120, 216] }
  },
  "rear": { "picture": "rear.pic", "width_m": 1.7 }
  ```

  `picture` is the cabin, 320 by 240, with the glass left clear; `view_h` is how far down the
  view out goes. `hood` is drawn under it in the car's paint, using the car's `paint_ramps`.
  Each dial is where its needle turns, the needle's length and what it reads at full sweep;
  `minis` are dials that only sit there. The wheel is a square picture turned about `at`.
  Everything but `picture` may be left out.
  `"auto": true` in a car's `drive` makes it an automatic. `"cylinders": 8` is how its engine
  sounds (four if left out). `"driven": "front"` (or `"all"`, or
  the default `"rear"`) is which wheels it drives: on a hard launch the front ones drag the car
  to one side (torque steer), all four do it less, and the back ones only when they spin.
  `"stock": { "Valves": "s-valves", "Rear diff": "s-diff" }` is its build sheet: for each
  slot, the part of the pack it left the factory with. A car bought or won comes with these
  fitted, each in a state near the car's own, and is then only what is fitted to it.
  `"optional": ["Seats"]` are the slots it will run without. A slot under the hood may be on the
  sheet too: its part is then real, and comes off onto the shelf rather than the floor. A car with no sheet is as before: whatever has not been changed is stock.
  `rear` is also how the car looks ahead of you on a road, and `"front": { "picture":
  "front.pic", "width_m": 1.7 }` is how it looks coming the other way. Other cars on a road are
  drawn as whichever of the pack's cars have these pictures, in their own paint, and whoever you
  race down a road is drawn as their car. With no picture a car is a plain shape. In town the
  same goes: the back of a car going your way, the front of one coming at you, and its side
  picture (mirrored for the other way) when it crosses; town traffic uses cars that have both a
  back and a front. The default pack's are made-up stand-ins: drop your own over them in the
  workshop.
- **parts**: one part to a `slot`; the slots are whatever the parts name. `torque` is a
  percentage more. A part with `boost` replaces the car's turbo. `"fits": ["umbra"]` keeps a part to those cars.
  Beyond torque a part can have `grip` (per cent more, for tires), `weight_lb` (what it adds;
  less than nothing saves weight), `gears` and `final` (a transmission in place of the car's own) and
  `redline` (a built engine's). `"curve": [[1000, 120], [4000, 300], [7000, 240]]` is a different
  engine altogether: its torque curve, in place of the car's. `"radar": true` makes it a radar detector for the road.
  `"needs": ["a 4-bolt diff"]` and `"gives": ["a 4-bolt diff"]` tie parts together: a part's
  needs must each be given by something else fitted, or the car will not run, and says which.
  `"holds": 380` is the torque, in pound-feet, a driveline part takes before it can break.
  `"brakes": 40` makes it the car's brakes, stopping 40 per cent harder than stock (0 for the
  stock ones); `"handling": 30` makes it the suspension, and a fast bend throws the car 30 per
  cent less. Both count for less as the part wears, down to three fifths at nothing, and a wet
  road makes both worse. They work on roads and in town, and the rollers show them.
  `"sound": { "loud": 40, "deep": 30, "rasp": 0, "intake": 0, "whistle": 0 }` is what it does
  to the car's sound, each a percentage more (or less): the exhaust's loudness, depth and rasp,
  the intake's roar, and the turbo's whistle and blow-off. They add up over what is fitted. A car
  with a build sheet and nothing in its exhaust slot (a part with `loud` on the sheet, or a slot
  called Exhaust system) runs straight out of the manifold: very loud, very rough.
  `"adjustable": true` makes suspension that can be set up with the `setup` action, from -2
  (soft, for the road) to 2 (stiff, for the strip): each step toward the strip is 4 per cent more
  grip off the line and 6 per cent less handling, and the other way the opposite.
  `"retune": true` means swapping it, on or off, leaves the engine needing a tune: it runs 15 per
  cent down until it is tuned, either on the car's own laptop at the rollers (which keeps its
  tune) or by the shop with `tuneup` (which puts it back on the factory map).
  `"rare": 6` makes it a factory part only some cars came with: that per cent of cars whose
  build sheet has its slot get it in place of the stock one, and the paper never sells it new.
  A spare whose `needs` are all met by other spares sells with them as a set, for 15 per cent
  more than apart; with them missing it fetches a fifth less.
  `"wears": 2` is the per cent of itself a pass down the strip takes off it, and four
  kilometers of road or town the same. Past half it costs a little power; at nothing it is done
  for and the car will not run. `"takes": ["Valves"]` names slots whose parts are finished with
  it when it wears out in use: a timing belt that lets go bends the valves.
  `"charges": true` makes it a battery: at 15 per cent or less it is flat and the car will not
  start, and a spot that does `charge` brings it back to 90. One that is done for takes no charge.
  Driving puts charge back. Sleeping with the lamps on takes 45 out, and a car that is not the
  one in the bay loses 3 a day; neither takes it below 5, so it is flat and never finished.
  `"slips": true` makes it a clutch, which does not break but slips: the car gets only what
  the clutch holds, every launch over that burns some of it away, and a worn one holds less.
  A pack can hold 120 parts; the paper and the bench turn over a page at a time.
  `"tuner": true` makes it a laptop and a cable, which opens the tune at the rollers.
  `"auto": true` or `false` on a transmission part makes the car an automatic or a manual.
  `"nitrous": { "gain": 35, "seconds": 8, "fill": 20 }` makes it a nitrous kit: while N (or
  Shift, or the N2O button on a phone) is held with the throttle down, the engine makes that
  much more, on the strip in gear above 2,500 rpm and on a road. A full bottle lasts that many
  seconds, a kit comes empty, and a spot that does `nitrous` fills it for `fill` dollars. It is
  not used when racing other people at the meet.
  `"side": "wing.pic"` is what it looks like on the car from the side: a picture the size of
  the car's own side picture, drawn over it in the garage, the yard and on the strip. Its clear
  pixels leave the car showing, so it can be only the wing, or the whole car again with the wing on.
  `"picture": "cone.pic"` is what the part looks like bolted on: it is drawn over its place
  under the hood, stretched to the box, in place of the stock part in the bay's picture. Without
  one, a fitted part is marked with a tag.
  At most 14 parts.
- **rivals**: in the order they turn up. `et` is their quarter mile in seconds. `limit` is the
  most money they will race for, `pinks` whether they will race for cars. The one with `king`
  must be last, races for cars only, and beating them wins the game.
  `"figure": "skeeter.pic"` is a picture of them, which stands by their car.
- `"season": { "days": 90, "hours_per_day": 12, "rain": 15 }`: `rain` is how many days in a
  hundred are wet. The first day never is.
- `"faults": [ { "says": "Jumped timing. Needs a belt.", "breaks": ["Timing belt"], "hidden":
  ["Valves"] } ]` is what can be wrong with a car sold as it stands: what the ad says, the slots
  whose parts are done for, and the ones done for that it does not mention. `"sellers": [ {
  "from": "Ohio", "ship": 120, "days": 3 } ]` is where they are, what bringing one home costs,
  and how many days the trailer takes (left out, it is there the same day). A car on a trailer
  shows in the yard with the day it gets there, and counts against the room in the yard.
- `"shootout": { "entry": 50, "purse": 400, "rounds": 3, "every": 7 }` holds one every
  seventh day. Left out, there is none.
- `"title": "title.pic"` is a picture for the title screen, 320 by 240. `"respray": { "cost": 60,
  "hours": 3 }` is what the `paint` action charges, and `"tuneup": { "cost": 80, "hours": 3 }`
  what the `tuneup` action does.
- **bets** and **paints** may be left out. So may `"rebuild": { "cost": 250, "cond": 85 }`:
  what an engine rebuild costs (plus a quarter of the car's price in the paper) and how healthy
  it comes back. An engine's health costs it power gently: at 50 per cent it makes about 78 per
  cent of its power.
- **cars** may have `"tank": 17`, in gallons. A small dial in the cockpit with `"reads": "gas"`
  shows what is in it.

### Maps

```json
"maps": {
  "town": {
    "title": "Town",
    "rows": ["BOT.CB",
             "G.BPOT",
             "HCOB.S"],
    "blocks": {
      "B": { "wall": "BRICK", "height": 16 },
      "H": { "wall": "WOOD", "height": 6, "to": "garage", "name": "Home" },
      "S": { "to": "lot", "name": "The strip" },
      "P": { "wall": "RED", "height": 5, "to": "station", "name": "Gas" }
    },
    "pitch": 64, "road": 8, "traffic": 8, "gas_per_km": 0.4, "hills": 7
  }
}
```

Each letter of a row is a block, the top row being the north side; a full stop is grass. There
is a street between every two blocks and one round the outside, and nothing beyond. A block has
a `wall` color and a `height` in meters, or neither for open ground. A block with `to` is
somewhere to go: it gets an awning (or a gold lot, if nothing is built on it), it is on the list
in the windshield under `name`, and pulling up beside it and pressing Enter puts you in that
place. `hills` is how high the ground rolls, in meters, up to 30; left out, the town is flat.
A block with `"water": true` is a pond: blue, flat, and not to be driven on.
`cops`, `limit` and `ticket` put police at that many corners, with a limit in miles an hour
and what a ticket costs; with no police there is no limit.
`drive:<map>` from a place starts you beside the block that leads to it. A block with
`road` in place of `to` is the way onto that road.

`"open": true` makes the map the middle of one world. Its roads are laid out on the ground from
its edge, each from the street it leaves by, bending and climbing as its stretches say, and
the places at their ends stand where the roads end. A road that starts at a place starts where
the road before it ended; one from a place back to the same place is bent round to close as a
loop. You drive out past the last street and on down the road with no change of view: the same
car, keys and windshield, with the road's traffic both ways, rock, trees, rails and water
beside it as its stretches say, and the world from above in the corner. Off the tar it is slow
going, and into what is solid beside the road is a crash, as in town. Pull up in a place's lot
and Enter goes in; its `road:` buttons put you back in the car in its lot facing down that road,
and Enter beside a block that leads to a road takes you to where it leaves town. A road takes
its `hours` and `gas_per_km` as you drive it, a share for each share of its length, and one with
a `rung` turns you round a little way down it until you have climbed that far. A road's police
sit beside it, its `limit` and `ticket` are the law on it, and out there he can be outrun: well
over the limit for twenty seconds and he is lost. A loop is turned all the way round, with its
water on the inside. `roadrace:` and `pokerrun:` are run out on the road too: a race starts side
by side in the place's lot with a count, the clutch and the transmission as on the strip (the transmission
is worked by hand only in a race), no police, and first to the far end; a run deals a card at
each sixth of the loop and is settled back where it began. Nitrous works anywhere you drive.
Racing other people down a road is still on the road view. Left out, each road is driven on a
road view of its own.

### Roads

```json
"roads": {
  "ridge": {
    "title": "Ridge road", "ends": ["map:town", "overlook"],
    "limit": 55, "ticket": 40, "traffic": 7, "cops": 2, "hours": 1, "gas_per_km": 0.25,
    "sky": "SKY", "ground": "GRASS",
    "parts": [
      { "len": 240, "left": "fields", "right": "fields" },
      { "len": 320, "curve": 0.7, "hill": 18, "left": "rock", "right": "drop" }
    ]
  }
}
```

A road runs between two `ends`. An end is a place, or `map:<map>` for the streets of a map, where
a block marked `"road": "<this road>"` is the way onto it and where you come out. From a place, a
spot that does `road:<road>` takes it. It is the same road both ways: driven from its second end,
the bends and climbs are turned about.

It is made of stretches (`parts`), first end first. Each has a `len` in meters (12 or more; the
whole road between 200 meters and 30 kilometers), one `curve` from -1 (hard left) to 1 (hard
right) that eases in and out, one `hill` in meters climbed (less than nothing falls; 80 at most),
and what is on its `left` and `right`:

| Beside the road | What it is | Leaving the road there |
| --- | --- | --- |
| `trees` (if left out) | woods | a crash |
| `rock` | a cutting | a crash |
| `drop` | a rail, and the valley | a crash |
| `fields` | open ground and a fence | only slow |
| `posts` | open ground and marker posts | only slow |
| `water` | a shore, and a lake or a river | a crash |

The rules of the road:

- You drive in the right-hand lane. `traffic` other cars are on it, half of them coming the
  other way in the left. Hitting one, or the trees, stops you dead for a second and takes three
  points off the car's health.
- At speed a bend throws the car to its outside, by the square of the speed: a bend of 1 cannot be
  held flat out.
- `cops` police are parked along it. Pass one at more than 10 mph over the `limit` and he comes
  after you. Stop, and the ticket is `ticket` dollars and two more for every mile an hour over
  you were seen at. Stay 25 over the limit for twenty seconds and you have lost him. Do neither
  for forty-five seconds, or crash with him behind you, and it is twice the ticket. He takes
  what you have if you do not have it all.
- A part with `"radar": true` fitted to the car is a detector: it beeps, and the screen says
  so, when police are within 220 meters ahead.
- Reaching the far end takes `hours` off the day. Escape turns round and puts you back where you
  set out, unless you are being chased. A town you came to by road has no stepping back out of it:
  pull up somewhere.
- It burns `gas_per_km` gallons a kilometer. Run dry and you walk home, as in town.
- The car is the one in the bay: what its engine makes for what it weighs, with its parts and
  its health, is how hard it pulls and how fast it will go, and its tires are how much a bend
  throws it. The default car with nothing done to it pulls 5 meters a second each second from
  rest and runs out at 125 mph.

**Leaving town.** When the block that leads onto a road is at the edge of its map, the street
beside it runs on out of town as the road: drive off the end of it and you are on the road
without stopping, at the speed you were doing, and coming the other way you roll in off it onto
that street. Pulling up beside the block and pressing Enter still works.

**Trucks and trailers.** `"rigs": 0.45` makes that share of a road's traffic trucks towing a
car on a trailer: longer to get past, and a little slower. Traffic runs quicker on a road with
a higher limit.

**A road that has to be earned.** `"rung": 6` shuts a road from its first end until six rivals
have been beaten. Coming back along it is always open.

**A poker run.** A spot that does `pokerrun:<road>` is a ride down that road and back to where
you are: it costs `"poker": { "entry": 20, "riders": 5 }` to ride, a card is dealt at each of
five stops along the way, and the best hand among you and the other riders takes everything
paid in. It is not a race: the police are out, and Escape drops out and leaves your money in
the pot. It takes two hours.

**Racing down a road.** A spot that does `roadrace:<road>`, in a place where rivals pull in, is
a race against whoever is there, bet on like a race on the strip: kicks, money, or cars. It is
counted down from three, side by side; there are no police, the other cars are still about, and
the first to the end wins. Escape, or running dry, loses it. How quick a rival is down a road
comes from their `et`: one who runs the quarter in 12 is some way quicker than one who runs it
in 17, and all of them lift for the bends. It takes two hours, as a race on the strip does, and
you are back where you set out. Winning for money counts as beating them.

A pack that names a picture it does not hold, a place that is not there, or a ramp that does not
exist is refused, and the screen says which.

## The meet

The engine opens no sockets itself. The page does (`web/wtk.js`), to the address it is given:
by default `../meet/shootout` beside the page, which is where the parlor keeps its room, or
whatever `engine.html?rooms=` names. `?name=` is what the player goes by. Opened from a file,
or with no server there, the meet says nobody can be reached and the rest of the game goes on.

The room is simple enough to keep anywhere. Everything is a line of JSON:

| Who says it | What | Meaning |
|---|---|---|
| A page, first | `{"t":"hello","name":"Mikey"}` | Let me in |
| The room | `{"t":"you","id":3,"members":[{"id":1,"name":"Ay"},...]}` | You are in, and who else is |
| The room | `{"t":"join","id":4,"name":"Bee"}` and `{"t":"left","id":4}` | Someone came or went |
| A page | anything else | Passed on with `"from": <id>` added, to the member `"to"` names, or to everyone else |

What the engines say to each other through it: `here` (the car and paint they are in), `dare`
(with a `stake`), `ok`, `no`, `never`, `staged`, `pos` (where they are on the strip, six times a
second), `slip` (their timeslip) and `quit`. Nothing a page receives is trusted further than it
must be: names are cut short, stakes must be ones the pack offers, and a car the pack does not
have is drawn as a plain shape. The timeslip is taken at its word, so this is for racing friends:
nothing stops a changed page from sending a time it did not run. Only kicks and money are raced
for online, not cars.

**Down a road.** When the pack has roads, the screen where a dare's stake is picked has a
"Where" box: picking it goes round the strip and each road. A dare down a road carries `road`
(its name in the pack) and `seed` (a number the other cars on it are dealt from, so both see
the same ones). Someone whose pack has no such road passes. Both drive the road from its first
end, each in their own engine: `staged` is sent on arriving at the line, the count from three
starts when the other's has been heard, `pos` carries `x` across the road as well, and `slip`
carries the time taken as `et`. The quicker time wins; the other car is shown where it last
said it was and cannot be run into. There are no police and no nitrous. Whoever is first waits
up to four minutes at the far end for the other.

## The file

`WPK1`, a u32 count, then for each file: u16 name length, the name, u32 length, the bytes. All
little-endian. A `.pic` is u16 width, u16 height, then (count, color) pairs; color `0xFFFF` is
clear.

## Balance

`engine/src/game/balance.rs` is a player made of code. It plays whole seasons of the default pack
the way a sensible person would: keeps its car running, races the next one up the ladder for what
it can afford to lose, races people it has beaten for money when that pays better than a job,
buys whatever takes most off its time for the money (with whatever that part needs), rebuilds a
tired engine, and changes to a quicker car when its own has gone as far as it can. It launches a
fifth of a second after the green, shifts near the redline and holds its lane by eye.

    cd engine && cargo test --lib balance -- --nocapture --ignored --test-threads 1

It prints each season (how it ended, the day each rung fell, where the hours and the money went,
what wore out and what let go), a year of parts cars (cost home against parting out, scrap and
whole), and how often holding the lane by hand goes wrong. It plays better than most people: it
never races anyone it cannot beat, so a person should take longer than it does.

What it found, and what changed, in November 2026:

- Racing anyone you had beaten paid every time, as often as you liked: rivals ran the same time
  every pass. Now a rival's time varies run to run (mostly within a tenth or two, now and then
  well off it), someone who has paid you will not bet again that day, two paid up in a day and
  word is out (the next one up the ladder still races you), and someone you have beaten bets
  half what he would.
- A parts car parted out never lost money, and made about $2,000: used factory parts sold back
  at 70 to 89 per cent of new. Now they fetch 15 to 24 per cent (anything else 55 to 74), sellers
  ask 70 to 124 per cent of what the car is worth, and stripping one is a day. Parting out now
  makes about $130 on average, and one in eight loses money.
- The stroker engine fitted any car, which made the cheap car as quick as the turbo one. It now
  fits the turbo car only.
- An engine's health cost it power one for one, so a worn-out car bought cheap and rebuilt for
  $250 was the best deal in the game. Now health costs power gently (half health is about 78 per
  cent of the power), and a rebuild costs the pack's price plus a quarter of the car's.

Later the same night, the shape of the climb:

- `balance::build_curve` measures what each dollar of upgrades takes off each car's time. A
  stock Turbo with a rebuilt engine ran 12.34, which beat ten rivals at once, and a built one
  10.26, far past the King's 11.9. The rivals now sit along these curves: the base car's best
  (about 14.6) is the last of its rivals, few rivals sit in the gap between the cars, and each
  Turbo rival from 13.3 down takes another upgrade. The King runs 10.7: the big turbo and the
  rest.
- The middle of the ladder bets up to $100 and the top up to $250 (a new stake), so saving for
  the Turbo, and for the big turbo, does not take the whole season.

With these, the bot beats the King around day 72 to 77, the climb spread over the season (the
base car's rivals by day 26, the Turbo around day 35, then a rung every few days). A person,
who loses now and then, should get there near the end of the season. Earlier in the night it was
day 45, earning more from racing
than from jobs; it wears out spark plugs, belts and brakes a few times a season, and a
front-wheel-drive car held by eye stays in its lane.

## What comes next

1. ~~The pack and its loader, with the garage and the car coming out of it.~~
2. ~~The workshop: a page where you drop in a car's picture, set its ground line and paint, see it
   in the garage, and save the pack.~~
3. ~~Parts, rivals and the paper as data, and the season's rules in the engine.~~
4. ~~Under the hood as a place where parts come off bolt by bolt. Rooms with their spots
   drawn and edited in the workshop, and parts and rivals edited there too.~~
5. ~~The view from the seat, the town as a map, gas, and both edited in the workshop.~~
6. ~~Racing other people on the strip.~~
7. ~~Parts that change more than torque, engines that break, and an order to the work under the hood.~~
8. ~~Roads out of town: bends, hills, traffic and police.~~
10. ~~Racing other people down a road.~~
9. ~~Racing rivals down a road, in a car that is as quick there as its parts make it.~~
