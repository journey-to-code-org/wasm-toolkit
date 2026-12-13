//! How a pass feels: shifts graded against where the next gear pulls harder, a best time kept for
//! each car, and screens that are drawn when the pack has no picture for them.

use engine::game::{Game, Owned, Scene, KEY_A, KEY_UP, KEY_X, KEY_LEFT, KEY_RIGHT};
use engine::gfx::Screen;
use engine::pack::{Manifest, Pack};
use engine::race::{Controls, Phase, Race, Shift};

fn manifest() -> Manifest {
    serde_json::from_str(&std::fs::read_to_string("../content/default/pack.json").unwrap()).unwrap()
}

/// The default pack as the tool packs it, if it has been built (`make engine`).
fn default_pack() -> Option<Vec<u8>> {
    std::fs::read("../web/default.pack").ok()
}

/// A pass alone in the umbra, changing up at `at` revs: its time, and how the shifts were graded.
fn pass_shifting_at(at: f64) -> (i32, u32, u32, Vec<Shift>) {
    let m = manifest();
    let d = &m.cars["umbra"].drive;
    let mut r = Race::new(d, 1.0, None, 0, 0);
    r.tick(Controls { stage: true, ..Controls::default() });
    let mut grades = Vec::new();
    for _ in 0..3000 {
        if r.phase == Phase::Slip {
            break;
        }
        let up = (r.gear == 0 && r.tree >= 46) || (r.gear > 0 && r.rpm > at - 1.0 && r.since_go > 0);
        let throttle = r.gear > 0 || r.rpm < d.launch;
        let before = r.shifts;
        r.tick(Controls { throttle, up, ..Controls::default() });
        if r.shifts > before {
            grades.push(r.last_shift.unwrap().0);
        }
    }
    (r.et, r.shifts, r.perfect, grades)
}

#[test]
fn a_shift_is_graded_by_where_the_next_gear_pulls_harder() {
    let m = manifest();
    let r = Race::new(&m.cars["umbra"].drive, 1.0, None, 0, 0);
    let redline = m.cars["umbra"].drive.redline;
    for g in 1..4 {
        let p = r.shift_point(g);
        assert!(p > redline - 1000.0 && p <= redline, "gear {g} at {p}");
    }
    let (early, _, early_perfect, early_grades) = pass_shifting_at(5500.0);
    let (good, shifts, perfect, grades) = pass_shifting_at(7000.0);
    let (late, ..) = pass_shifting_at(redline + 100.0);
    assert!(shifts >= 3 && perfect == shifts, "{grades:?}");
    assert!(early_perfect == 0 && early_grades.iter().all(|g| *g == Shift::Early), "{early_grades:?}");
    // The grades tell the truth: the perfect pass is the quicker one, and sitting on the limiter is slowest.
    assert!(good < early && early < late, "{good} {early} {late}");
    assert_eq!(Shift::Perfect.words(), "PERFECT SHIFT");
}

fn click(g: &mut Game, x: i32, y: i32) {
    g.tick(0, x, y);
    g.tick(KEY_A, x, y);
    g.tick(0, x, y);
}

/// Out to the lot in the umbra, and a race against whoever is there.
fn race_at_the_lot(bytes: &[u8], seed: u32, best: Option<i32>) -> Game {
    engine::host::store(b"");
    let mut g = Game::new(Pack::parse(bytes));
    g.seed(seed);
    g.tick(KEY_A, 0, 0);
    g.tick(0, 0, 0);
    g.state.cars.push(Owned::new("umbra", Some("RED".into()), 90));
    g.state.cur = Some(0);
    if let Some(et) = best {
        g.state.best.insert("umbra".into(), et);
    }
    g.who = 12;
    for (x, y) in [(150, 130), (40, 186), (30, 185)] {
        click(&mut g, x, y);
    }
    assert_eq!(g.scene, Scene::Race);
    g
}

/// Stage, launch on green, change up near the shift point and hold the lane, to the slip.
fn drive(g: &mut Game) {
    g.tick(KEY_A, 0, 0);
    for _ in 0..3000 {
        let r = g.race.as_ref().unwrap();
        if r.phase == Phase::Slip {
            break;
        }
        let go = r.gear == 0 && r.tree >= 46;
        let up = go || (r.gear > 0 && r.since_go > 0 && r.rpm >= r.shift_point(r.gear) - 100.0);
        let steer = if r.drift > 0.3 { KEY_LEFT } else if r.drift < -0.3 { KEY_RIGHT } else { 0 };
        let keys = KEY_UP | steer | if up { KEY_X } else { 0 };
        g.tick(keys, 0, 0);
        g.tick(KEY_UP | steer, 0, 0);
    }
}

#[test]
fn a_clean_pass_is_kept_as_the_best_for_that_car() {
    let Some(bytes) = default_pack() else { return };
    let mut g = race_at_the_lot(&bytes, 3, None);
    drive(&mut g);
    let r = g.race.as_ref().unwrap();
    assert!(r.et > 0 && r.out == 0 && !r.red, "a clean pass: {} {} {}", r.et, r.out, r.red);
    assert!(r.new_best, "the first clean pass is the best yet");
    assert_eq!(g.state.best.get("umbra"), Some(&r.et));
    // A slower best stays as it was; a quicker one is beaten.
    let et = r.et;
    let mut h = race_at_the_lot(&bytes, 3, Some(et - 500));
    // The best is the car's, and is shown while staged.
    assert_eq!(h.race.as_ref().unwrap().best, et - 500);
    drive(&mut h);
    assert!(!h.race.as_ref().unwrap().new_best);
    assert_eq!(h.state.best.get("umbra"), Some(&(et - 500)));
}

fn colours(s: &Screen, x0: i32, y0: i32, x1: i32, y1: i32) -> usize {
    let mut seen = std::collections::BTreeSet::new();
    for y in y0..y1 {
        for x in x0..x1 {
            seen.insert(s.at(x, y));
        }
    }
    seen.len()
}

#[test]
fn a_title_and_a_place_with_no_picture_are_drawn_anyway() {
    let Some(bytes) = default_pack() else { return };
    engine::host::store(b"");
    let mut g = Game::new(Pack::parse(&bytes));
    g.seed(2);
    let mut s = Screen::new();
    // The default pack has no title picture: the title is a street at night with the car on it.
    assert!(g.pack.manifest.title.is_none());
    for _ in 0..30 {
        g.tick(0, 0, 0);
    }
    g.draw(&mut s);
    assert!(colours(&s, 0, 0, 320, 240) > 40, "{}", colours(&s, 0, 0, 320, 240));
    // A place with no picture of its own is a scene, not a flat colour.
    g.tick(KEY_A, 0, 0);
    g.tick(0, 0, 0);
    g.state.cars.push(Owned::new("umbra", Some("RED".into()), 90));
    g.state.cur = Some(0);
    click(&mut g, 150, 130);
    assert_eq!(g.state.place, "lot");
    g.draw(&mut s);
    assert!(colours(&s, 0, 0, 320, 120) > 12, "{}", colours(&s, 0, 0, 320, 120));
}
