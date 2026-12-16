//! Salt Road: a caravan crosses the desert, one choice at a time.
//!
//! A whole application written with mac-toolbox-gui. The window, its seven
//! screens and the menus are functions that say what is there and what a click
//! does. `#[window]` and `#[menu_bar]` read them when the program is compiled
//! and write the `DLOG`, `DITL`, `MENU` and `MBAR` resources; what runs on the
//! Mac is the same functions with the fixed parts taken out. Every sentence the
//! game says is a `STR ` resource (`p_rsrc!`), and its pictures are drawn with
//! QuickDraw.
//!
//! Build: just build-gui-example salt_road   (PowerPC)
//!        just build-gui-example-68k salt_road
#![cfg_attr(any(target_arch = "m68k", target_arch = "powerpc"), no_std, no_main)]
#![forbid(unsafe_code)]

use mac_toolbox_gui::*;

/// Miles from the market at Tamrit to the coast.
const ROAD: i16 = 600;

/// The pictures, which `draw_scene` draws.
#[derive(Clone, Copy, PartialEq)]
enum Scene { Title, DryWell, Storm, Traders, Coast, Bones }

/// A picture is drawn again when it is another one.
impl Key for Scene {
    fn key(self) -> i32 {
        self as i32
    }
}

// ---------------------------------------------------------------------------
// The game's data
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Screen { Title, SetOut, Market, Road, Happening, Well, End }

#[derive(Clone, Copy, PartialEq)]
enum Role { Merchant, Guide, Smith }

#[derive(Clone, Copy, PartialEq)]
enum Pace { Steady, Hard }

#[derive(Clone, Copy, PartialEq)]
enum Good { Water, Dates, Camel }

impl Good {
    fn price(self) -> i16 {
        match self { Good::Water => 2, Good::Dates => 3, Good::Camel => 25 }
    }
}

#[derive(Clone, Copy)]
enum Then { Nothing, LoseWater(i16), LoseCamel, Coins(i16), Wait(i16), DrawWater }

/// One thing the player can answer a happening with. It is shown as a button.
#[derive(Clone, Copy)]
struct Choice {
    text: Words,
    then: Then,
}

impl Titled for Choice {
    fn title(&self) -> Words {
        self.text
    }
}

struct Happening {
    story: Words,
    scene: Scene,
    choices: &'static [Choice],
}

const HAPPENINGS: [Happening; 3] = [
    Happening {
        story: p_rsrc!("The well at Bir Sefar is nearly dry. A rope and a bucket lie beside it."),
        scene: Scene::DryWell,
        choices: &[
            Choice { text: p_rsrc!("1  Lower the bucket"), then: Then::DrawWater },
            Choice { text: p_rsrc!("2  Press on without water"), then: Then::Nothing },
        ],
    },
    Happening {
        story: p_rsrc!("The sky turns the colour of brass. A sandstorm is coming from the south."),
        scene: Scene::Storm,
        choices: &[
            Choice { text: p_rsrc!("1  Make camp and wait two days"), then: Then::Wait(2) },
            Choice { text: p_rsrc!("2  Push through it"), then: Then::LoseCamel },
            Choice { text: p_rsrc!("3  Go around, and drink more"), then: Then::LoseWater(4) },
        ],
    },
    Happening {
        story: p_rsrc!("Traders from the north offer forty coins for a camel."),
        scene: Scene::Traders,
        choices: &[
            Choice { text: p_rsrc!("1  Sell them a camel"), then: Then::Coins(40) },
            Choice { text: p_rsrc!("2  Decline"), then: Then::Nothing },
        ],
    },
];

/// A line of the best journeys.
#[derive(Clone, Copy)]
struct Score {
    name: Str<20>,
    points: i16,
}

/// The caravan and its leader. A saved game is one of these (`Record`, below).
#[derive(Clone, Copy)]
struct Journey {
    name: Str<20>,
    role: Role,
    pace: Pace,
    day: i16,
    miles: i16,
    water: i16,
    dates: i16,
    coins: i16,
    camels: i16,
}

/// What a happening or the end tells the player, and what they can answer.
#[derive(Clone, Copy)]
struct Telling {
    story: Words,
    scene: Scene,
    choices: &'static [Choice],
}

/// The bucket over the well.
#[derive(Clone, Copy)]
struct Well {
    swing: i16,
    swing_by: i16,
    pulls: i16,
}

/// The game: one struct. It is the application and its one window.
struct Game {
    screen: Screen,
    journey: Journey,
    telling: Telling,
    well: Well,
    /// Counts the road's animation.
    frame: i16,
    score: i16,
    best: [Option<Score>; 5],
    sound: bool,
}

// ---------------------------------------------------------------------------
// The menus
// ---------------------------------------------------------------------------

impl App for Game {
    fn new() -> Self {
        Game::at_title()
    }

    #[menu_bar]
    fn menus(&mut self, ui: &mut Menus<Self>) {
        ui.apple_menu(|ui| {
            if ui.button("About Salt Road...").clicked() {
                ui.run_dialog(&mut About);
            }
        });
        ui.menu_button("File", |ui| {
            if ui.add(Button::new("New Journey").shortcut('N')).clicked() {
                if !self.under_way() || ui.confirm(p_rsrc!("Abandon this journey and start another?")) {
                    self.start();
                }
            }
            if ui.add(Button::new("Open...").shortcut('O')).clicked() {
                if let Some(saved) = ui.open_record::<_, Journey>() {
                    self.start();
                    self.journey = saved;
                    self.screen = Screen::Road;
                }
            }
            if ui.add_enabled(self.under_way(), Button::new("Save As...").shortcut('S')).clicked() {
                ui.save_record(p_rsrc!("Save this journey as:"), &self.journey);
            }
            ui.separator();
            if ui.add(Button::new("Quit").shortcut('Q')).clicked() {
                ui.quit();
            }
        });
        ui.edit_menu();
        ui.menu_button("Options", |ui| {
            ui.checkbox(&mut self.sound, "Sound");
        });
    }
}

// ---------------------------------------------------------------------------
// The window: seven screens, one shown at a time
// ---------------------------------------------------------------------------

#[window(id = 128, title = "Salt Road", at = (16, 44))]
impl Game {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        match self.screen {
            Screen::Title => self.title(ui),
            Screen::SetOut => self.set_out(ui),
            Screen::Market => self.market(ui),
            Screen::Road => self.road(ui),
            Screen::Happening => self.happening(ui),
            Screen::Well => self.well(ui),
            Screen::End => self.end(ui),
        }
    }

    fn title(&mut self, ui: &mut Ui<Self>) {
        ui.paint([456, 200], Scene::Title, |area, port| draw_scene(Scene::Title, area, port));
        ui.label("Six hundred miles of desert lie between you and the coast.");
        if ui.add(Button::new("New Journey").default()).clicked() {
            self.start();
        }
    }

    fn set_out(&mut self, ui: &mut Ui<Self>) {
        ui.label("Who leads the caravan?");
        ui.horizontal(|ui| {
            ui.label("Name:");
            ui.text_edit_singleline(&mut self.journey.name);
        });
        ui.radio_value(&mut self.journey.role, Role::Merchant, "Merchant: starts with 60 coins");
        ui.radio_value(&mut self.journey.role, Role::Guide, "Guide: draws more water from a well");
        ui.radio_value(&mut self.journey.role, Role::Smith, "Smith: camels survive the storm");
        if ui.add_enabled(!self.journey.name.is_empty(), Button::new("To the market").default()).clicked() {
            self.journey.coins = if self.journey.role == Role::Merchant { 60 } else { 40 };
            self.journey.camels = 1;
            self.screen = Screen::Market;
        }
    }

    fn market(&mut self, ui: &mut Ui<Self>) {
        ui.label("The market at Tamrit. Buy what the road will ask of you.");
        ui.horizontal(|ui| {
            ui.label("Coins:");
            ui.label(self.journey.coins);
        });
        self.stock(ui, "Water skins, 2 coins", Good::Water);
        self.stock(ui, "Sacks of dates, 3 coins", Good::Dates);
        self.stock(ui, "Camels, 25 coins", Good::Camel);
        if ui.add(Button::new("Set out").default()).clicked() {
            if self.journey.camels == 0 {
                ui.alert(p_rsrc!("A caravan needs at least one camel."));
            } else {
                self.screen = Screen::Road;
            }
        }
    }

    /// One line of the market: what is on offer, how many the caravan has, and a
    /// button either side to sell one or buy one.
    fn stock(&mut self, ui: &mut Ui<Self>, label: &str, good: Good) {
        ui.horizontal(|ui| {
            ui.add_sized([200, 16], Label::new(label));
            if ui.button("-").clicked() && !self.journey.sell(good) {
                self.beep(ui);
            }
            ui.label(self.journey.owned(good));
            if ui.button("+").clicked() && !self.journey.buy(good) {
                self.beep(ui);
            }
        });
    }

    fn road(&mut self, ui: &mut Ui<Self>) {
        // The road moves ten times a second for as long as this screen is shown.
        if ui.every(6) {
            self.frame += 1;
            if self.frame % 10 == 0 {
                self.pass_days(1, self.journey.miles_a_day(), ui);
            }
        }
        ui.paint([456, 120], self.frame, |area, port| self.draw_road(area, port));
        ui.horizontal(|ui| {
            ui.label("Day");
            ui.label(self.journey.day);
            ui.label("Miles");
            ui.label(self.journey.miles);
            ui.label("Water");
            ui.label(self.journey.water);
            ui.label("Dates");
            ui.label(self.journey.dates);
            ui.label("Camels");
            ui.label(self.journey.camels);
        });
        ui.horizontal(|ui| {
            ui.radio_value(&mut self.journey.pace, Pace::Steady, "Steady");
            ui.radio_value(&mut self.journey.pace, Pace::Hard, "Hard");
            if ui.button("Rest a day").clicked() {
                self.pass_days(1, 0, ui);
            }
        });
    }

    fn happening(&mut self, ui: &mut Ui<Self>) {
        ui.paint([456, 120], self.telling.scene, |area, port| draw_scene(self.telling.scene, area, port));
        ui.add_sized([456, 48], Label::new(self.telling.story));
        // A button for each choice, four at most. The number keys answer too.
        let mut chosen = ui.buttons(4, self.telling.choices);
        if let Some(key @ b'1'..=b'4') = ui.key_pressed() {
            chosen = Some((key - b'1') as usize);
        }
        if let Some(index) = chosen {
            self.choose(index, ui);
        }
    }

    fn well(&mut self, ui: &mut Ui<Self>) {
        if ui.every(6) {
            self.well.swing();
        }
        ui.label("Let the bucket go when it hangs over the well.");
        let clicked = ui.paint([456, 160], self.well.swing, |area, port| self.draw_well(area, port)).clicked();
        ui.horizontal(|ui| {
            ui.label("Tries left:");
            ui.label(self.well.pulls);
        });
        if clicked || ui.key_pressed() == Some(b' ') {
            self.let_go(ui);
        }
    }

    fn end(&mut self, ui: &mut Ui<Self>) {
        // Kept low: with the best journeys below, the window has to fit a 342-line screen.
        ui.paint([456, 64], self.telling.scene, |area, port| draw_scene(self.telling.scene, area, port));
        ui.add_sized([456, 32], Label::new(self.telling.story));
        ui.horizontal(|ui| {
            ui.label("Score:");
            ui.label(self.score);
        });
        ui.label("Best journeys");
        ui.paint([300, 80], self.score, |area, port| self.draw_best(area, port));
        if ui.add(Button::new("New Journey").default()).clicked() {
            self.start();
        }
    }
}

// ---------------------------------------------------------------------------
// The journey's own rules. They know nothing of the window.
// ---------------------------------------------------------------------------

impl Journey {
    const fn new() -> Self {
        Journey { name: Str::new(), role: Role::Merchant, pace: Pace::Steady, day: 1, miles: 0, water: 0, dates: 0, coins: 0, camels: 0 }
    }

    fn owned(&self, good: Good) -> i16 {
        match good { Good::Water => self.water, Good::Dates => self.dates, Good::Camel => self.camels }
    }

    fn owned_mut(&mut self, good: Good) -> &mut i16 {
        match good { Good::Water => &mut self.water, Good::Dates => &mut self.dates, Good::Camel => &mut self.camels }
    }

    /// `false` if there are not the coins for it.
    fn buy(&mut self, good: Good) -> bool {
        let can = self.coins >= good.price();
        if can {
            self.coins -= good.price();
            *self.owned_mut(good) += 1;
        }
        can
    }

    /// `false` if there is none to sell.
    fn sell(&mut self, good: Good) -> bool {
        let can = self.owned(good) > 0;
        if can {
            *self.owned_mut(good) -= 1;
            self.coins += good.price();
        }
        can
    }

    fn pass(&mut self, days: i16, miles_a_day: i16) {
        self.day += days;
        self.miles += days * miles_a_day;
        self.water -= days * self.camels;
        self.dates -= days;
    }

    fn miles_a_day(&self) -> i16 {
        match self.pace { Pace::Steady => 12, Pace::Hard => 18 }
    }

    fn has_run_dry(&self) -> bool {
        self.water < 0 || self.dates < 0
    }

    fn has_arrived(&self) -> bool {
        self.miles >= ROAD
    }

    fn score(&self) -> i16 {
        if self.has_arrived() { 500 - self.day * 5 + self.coins + self.camels * 25 } else { self.miles / 4 }
    }
}

impl Well {
    const fn new() -> Self {
        Well { swing: 0, swing_by: 4, pulls: 0 }
    }

    fn swing(&mut self) {
        self.swing += self.swing_by;
        if self.swing <= 0 || self.swing >= 100 {
            self.swing_by = -self.swing_by;
        }
    }

    fn is_over_the_well(&self) -> bool {
        (self.swing - 50).abs() <= 8
    }
}

// ---------------------------------------------------------------------------
// What happens: ordinary methods. None of them mentions an item of the window.
// ---------------------------------------------------------------------------

impl Game {
    fn at_title() -> Self {
        Game {
            screen: Screen::Title,
            journey: Journey::new(),
            telling: Telling { story: Words::EMPTY, scene: Scene::Title, choices: &[] },
            well: Well::new(),
            frame: 0,
            score: 0,
            best: [None; 5],
            sound: true,
        }
    }

    fn under_way(&self) -> bool {
        matches!(self.screen, Screen::Market | Screen::Road | Screen::Happening | Screen::Well)
    }

    fn start(&mut self) {
        *self = Game { screen: Screen::SetOut, best: self.best, sound: self.sound, ..Game::at_title() };
    }

    fn beep(&self, ui: &mut Ui<Self>) {
        if self.sound {
            ui.beep();
        }
    }

    // ---- the road ----

    fn pass_days(&mut self, days: i16, miles_a_day: i16, ui: &mut Ui<Self>) {
        self.journey.pass(days, miles_a_day);
        if self.journey.has_run_dry() {
            self.finish(p_rsrc!("The water skins are empty. The desert keeps what it is given."), Scene::Bones);
        } else if self.journey.has_arrived() {
            self.finish(p_rsrc!("Salt air, and the white walls of the coast. You have arrived."), Scene::Coast);
        } else if miles_a_day > 0 && ui.random() as u16 % 5 == 0 {
            self.happen(ui.random() as u16 as usize % HAPPENINGS.len());
        }
    }

    // ---- happenings ----

    fn happen(&mut self, which: usize) {
        let Some(happening) = HAPPENINGS.get(which) else { return };
        self.telling = Telling { story: happening.story, scene: happening.scene, choices: happening.choices };
        self.screen = Screen::Happening;
    }

    fn choose(&mut self, index: usize, ui: &mut Ui<Self>) {
        let Some(choice) = self.telling.choices.get(index) else { return };
        self.screen = Screen::Road;
        match choice.then {
            Then::Nothing => {}
            Then::LoseWater(skins) => self.journey.water -= skins,
            Then::LoseCamel => {
                if self.journey.role != Role::Smith && self.journey.camels > 0 {
                    self.journey.camels -= 1;
                }
            }
            Then::Coins(coins) => {
                if self.journey.camels > 1 {
                    self.journey.camels -= 1;
                    self.journey.coins += coins;
                }
            }
            Then::Wait(days) => self.pass_days(days, 0, ui),
            Then::DrawWater => {
                self.well = Well { pulls: 3, ..Well::new() };
                self.screen = Screen::Well;
            }
        }
    }

    // ---- the well ----

    fn let_go(&mut self, ui: &mut Ui<Self>) {
        if self.well.is_over_the_well() {
            self.journey.water += if self.journey.role == Role::Guide { 6 } else { 4 };
            self.beep(ui);
        }
        self.well.pulls -= 1;
        if self.well.pulls == 0 {
            self.screen = Screen::Road;
        }
    }

    // ---- the end ----

    fn finish(&mut self, story: Words, scene: Scene) {
        self.telling = Telling { story, scene, choices: &[] };
        self.score = self.journey.score();
        let mut entry = Score { name: self.journey.name, points: self.score };
        for place in self.best.iter_mut() {
            match place {
                Some(held) if held.points >= entry.points => {}
                Some(held) => core::mem::swap(held, &mut entry),
                None => {
                    *place = Some(entry);
                    break;
                }
            }
        }
        self.screen = Screen::End;
    }

    // ---- drawing, with QuickDraw ----

    /// The caravan in the middle, dunes going by.
    fn draw_road(&self, area: Rect, port: &mut Port) {
        let ground = area.bottom - 24;
        port.move_to(area.left, ground);
        port.line_to(area.right, ground);
        let width = area.right - area.left;
        for dune in 0..4 {
            let left = area.right - (self.frame * 4 + dune * 150) % (width + 120);
            port.frame_oval(Rect { top: ground - 30, left, bottom: ground + 30, right: left + 120 });
        }
        let step = self.frame % 2 * 2;
        for camel in 0..self.journey.camels.min(8) {
            let left = area.left + 40 + camel * 44;
            port.paint_oval(Rect { top: ground - 26, left, bottom: ground - 10, right: left + 30 });
            port.paint_rect(Rect { top: ground - 12, left: left + 4 + step, bottom: ground, right: left + 7 + step });
            port.paint_rect(Rect { top: ground - 12, left: left + 22 - step, bottom: ground, right: left + 25 - step });
        }
    }

    /// The best journeys, one to a line: who, and how many points.
    fn draw_best(&self, area: Rect, port: &mut Port) {
        let mut line = area.top + 12;
        for best in self.best.iter().flatten() {
            port.move_to(area.left, line);
            port.draw_text(&best.name);
            port.move_to(area.left + 220, line);
            port.draw_number(best.points);
            line += 16;
        }
    }

    /// The well in the middle, the bucket swinging on its rope above it.
    fn draw_well(&self, area: Rect, port: &mut Port) {
        let middle = (area.left + area.right) / 2;
        port.frame_rect(Rect { top: area.bottom - 40, left: middle - 30, bottom: area.bottom, right: middle + 30 });
        let bucket = area.left + 28 + self.well.swing * 4;
        port.move_to(middle, area.top);
        port.line_to(bucket, area.top + 60);
        port.paint_rect(Rect { top: area.top + 60, left: bucket - 8, bottom: area.top + 78, right: bucket + 8 });
    }
}

// ---------------------------------------------------------------------------
// The pictures
// ---------------------------------------------------------------------------

/// A row of dunes along the bottom of `area`.
fn draw_dunes(area: Rect, port: &mut Port) {
    let ground = area.bottom - 16;
    for dune in 0..4 {
        let left = area.left - 30 + dune * (area.right - area.left) / 3;
        port.frame_oval(Rect { top: ground - 24, left, bottom: ground + 40, right: left + 150 });
    }
}

fn draw_scene(scene: Scene, area: Rect, port: &mut Port) {
    let middle = (area.left + area.right) / 2;
    let ground = area.bottom - 16;
    port.frame_rect(area);
    match scene {
        // The sun over the dunes.
        Scene::Title => {
            port.paint_oval(Rect { top: area.top + 12, left: middle - 20, bottom: area.top + 52, right: middle + 20 });
            draw_dunes(area, port);
        }
        // A well with nothing on its rope.
        Scene::DryWell => {
            port.frame_rect(Rect { top: ground - 30, left: middle - 30, bottom: ground, right: middle + 30 });
            port.move_to(middle - 30, ground - 30);
            port.line_to(middle, area.top + 14);
            port.line_to(middle + 30, ground - 30);
            port.move_to(middle, area.top + 14);
            port.line_to(middle, ground - 36);
            port.move_to(area.left, ground);
            port.line_to(area.right, ground);
        }
        // Sand in the wind.
        Scene::Storm => {
            for streak in 0..12 {
                let left = area.left + 10 + streak * 36;
                port.move_to(left, area.top + 10 + streak % 3 * 8);
                port.line_to(left + 50, area.bottom - 10 - streak % 4 * 6);
            }
        }
        // Three tents.
        Scene::Traders => {
            for tent in 0..3 {
                let peak = area.left + 90 + tent * 130;
                port.move_to(peak - 40, ground);
                port.line_to(peak, ground - 50);
                port.line_to(peak + 40, ground);
                port.line_to(peak - 40, ground);
            }
        }
        // White walls, and the sea beyond them.
        Scene::Coast => {
            port.move_to(area.left, ground - 30);
            port.line_to(area.right, ground - 30);
            for wave in 0..5 {
                port.move_to(area.left + 20 + wave * 90, ground - 14);
                port.line_to(area.left + 60 + wave * 90, ground - 14);
            }
            port.frame_rect(Rect { top: ground - 60, left: middle - 60, bottom: ground - 30, right: middle - 10 });
            port.frame_rect(Rect { top: ground - 74, left: middle - 10, bottom: ground - 30, right: middle + 30 });
        }
        // What the desert keeps.
        Scene::Bones => {
            port.frame_oval(Rect { top: ground - 34, left: middle - 16, bottom: ground - 6, right: middle + 16 });
            port.move_to(middle - 60, ground);
            port.line_to(middle - 30, ground - 8);
            port.move_to(middle + 30, ground - 8);
            port.line_to(middle + 60, ground);
            draw_dunes(area, port);
        }
    }
}

// ---------------------------------------------------------------------------
// A saved journey: 35 bytes
// ---------------------------------------------------------------------------

impl Record<35> for Journey {
    const FILE_TYPE: [u8; 4] = *b"SRJy";
    const CREATOR: [u8; 4] = *b"SRd1";

    /// The name (its length, then 20 characters), the role, the pace, six numbers.
    fn to_bytes(&self) -> [u8; 35] {
        let mut bytes = [0; 35];
        let name = self.name.as_bytes();
        bytes[0] = name.len() as u8;
        for (to, from) in bytes[1..21].iter_mut().zip(name) {
            *to = *from;
        }
        bytes[21] = self.role as u8;
        bytes[22] = self.pace as u8;
        let numbers = [self.day, self.miles, self.water, self.dates, self.coins, self.camels];
        for (to, number) in bytes[23..].chunks_exact_mut(2).zip(numbers) {
            to.copy_from_slice(&number.to_be_bytes());
        }
        bytes
    }

    /// A file can hold anything: what does not look like a journey is refused.
    fn from_bytes(bytes: &[u8; 35]) -> Option<Self> {
        let name = bytes[1..21].get(..bytes[0] as usize)?;
        let role = match bytes[21] { 0 => Role::Merchant, 1 => Role::Guide, 2 => Role::Smith, _ => return None };
        let pace = match bytes[22] { 0 => Pace::Steady, 1 => Pace::Hard, _ => return None };
        let mut numbers = [0i16; 6];
        for (number, from) in numbers.iter_mut().zip(bytes[23..].chunks_exact(2)) {
            *number = i16::from_be_bytes([from[0], from[1]]);
        }
        let [day, miles, water, dates, coins, camels] = numbers;
        if numbers.iter().any(|n| *n < 0) || miles > ROAD {
            return None;
        }
        let mut journey = Journey { name: Str::new(), role, pace, day, miles, water, dates, coins, camels };
        journey.name.set(name);
        Some(journey)
    }
}

// ---------------------------------------------------------------------------
// The About box: a dialog
// ---------------------------------------------------------------------------

struct About;

#[window(id = 129, title = "About Salt Road", at = (100, 100), modal)]
impl About {
    fn ui(&mut self, ui: &mut Ui<Self>) {
        ui.paint([228, 100], Scene::Title, |area, port| draw_scene(Scene::Title, area, port));
        ui.label("Salt Road 1.0");
        ui.label("An example of mac-toolbox-gui.");
        if ui.add(Button::new("OK").default()).clicked() {
            ui.close();
        }
    }
}

run_app!(Game);
