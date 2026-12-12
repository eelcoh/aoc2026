use std::time::UNIX_EPOCH;

use ambit_caps_sim::SimDir;
use ambit_tui_sim::{Sim, SimClock};

const EXAMPLE: &str = include_str!("../../../input/day01-example.txt");

fn start(folder: SimDir) -> Sim<punk_tui::App> {
    let clock = SimClock::at(UNIX_EPOCH);
    Sim::new(aoc::init(folder, clock.clone()), clock, 56, 20)
}

#[test]
fn shows_both_example_answers() {
    let folder = SimDir::new();
    folder.file("input/day01-example.txt", EXAMPLE);
    let mut sim = start(folder);

    let screen = sim.screen();
    for text in [
        "Save personal input as input/day01.txt",
        "Part 1",
        "186276",
        "Part 2",
        "193050",
    ] {
        assert!(screen.contains(text), "{screen}");
    }

    sim.key('r');
    assert!(
        sim.screen()
            .contains("Save your personal input as input/day01.txt.")
    );
    sim.key('e');
    assert!(sim.screen().contains("186276"));

    sim.key('q');
    assert!(sim.quit());
}

#[test]
fn reports_missing_and_invalid_input_then_reloads() {
    let folder = SimDir::new();
    let mut sim = start(folder.clone());
    assert!(sim.screen().contains("Could not load input"));

    folder.file("input/day01.txt", "2\nwrong\n3");
    sim.key('r');
    assert!(sim.screen().contains("Expected an integer ID on line 2."));

    folder.file("input/day01.txt", "2\n5\n2\n3\n2\n5\n7\n");
    sim.key('r');
    let screen = sim.screen();
    assert!(screen.contains("30"), "{screen}");
    assert!(screen.contains("105"), "{screen}");
}

#[test]
fn switches_days_and_solves_the_robot_program() {
    let folder = SimDir::new();
    folder.file("input/day01-example.txt", EXAMPLE);
    folder.file("input/day02.txt", "roygbv");
    folder.file(
        "input/day02-example.txt",
        include_str!("../../../input/day02-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('2');
    let screen = sim.screen();
    for text in ["Fulminating Farmland", "input/day02.txt", "│11", "│31"] {
        assert!(screen.contains(text), "{screen}");
    }

    sim.key('e');
    let screen = sim.screen();
    assert!(screen.contains("│16"), "{screen}");
    assert!(screen.contains("│25"), "{screen}");

    sim.key('1');
    assert!(sim.screen().contains("186276"));
}

#[test]
fn counts_aligned_and_rotated_squares() {
    let folder = SimDir::new();
    folder.file(
        "input/day03-example.txt",
        include_str!("../../../input/day03-example.txt"),
    );
    let mut sim = start(folder.clone());

    sim.key('3');
    let screen = sim.screen();
    for text in ["Foggy Forest", "Example", "│30", "│50"] {
        assert!(screen.contains(text), "{screen}");
    }

    folder.file("input/day03.txt", ".#.\n#.#\n.#.\n");
    sim.key('r');
    let screen = sim.screen();
    for text in ["input/day03.txt", "│0", "│1"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn shows_the_separate_and_combined_barcode_costs() {
    let folder = SimDir::new();
    folder.file(
        "input/day04-example.txt",
        include_str!("../../../input/day04-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('4');
    let screen = sim.screen();
    for text in ["Perilous Pier", "Example", "│16", "│29"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn shows_the_microwave_sums() {
    let folder = SimDir::new();
    folder.file(
        "input/day05-example.txt",
        include_str!("../../../input/day05-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('5');
    let screen = sim.screen();
    for text in ["Fancy Microwave", "Example", "│4268", "│35332647"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn shows_the_center_and_oriented_airfield_coordinates() {
    let folder = SimDir::new();
    folder.file(
        "input/day06-example.txt",
        include_str!("../../../input/day06-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('6');
    let screen = sim.screen();
    for text in ["Obscured Airfield", "│6", "│12,22"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn shows_the_shovel_and_solves_coupled_location_rules() {
    let folder = SimDir::new();
    folder.file(
        "input/day07-example.txt",
        include_str!("../../../input/day07-example.txt"),
    );
    let mut sim = start(folder.clone());

    sim.key('7');
    let screen = sim.screen();
    for text in ["Lava Flows", "│10185,13797", "X is undetermined"] {
        assert!(screen.contains(text), "{screen}");
    }

    folder.file(
        "input/day07.txt",
        "SHOVEL is +2,-3 from A\nA is at 10,20\nX is between B and A\nB is +4,+6 from X",
    );
    sim.key('r');
    let screen = sim.screen();
    for text in ["│12,17", "│14,26"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn displays_both_word_pass_windows() {
    let folder = SimDir::new();
    folder.file(
        "input/day08-example.txt",
        include_str!("../../../input/day08-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('8');
    let screen = sim.screen();
    for text in ["Word Pass", "│dceacbed", "│edebcaac"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn displays_the_mainboard_print_times() {
    let folder = SimDir::new();
    folder.file(
        "input/day09-example.txt",
        include_str!("../../../input/day09-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('9');
    let screen = sim.screen();
    assert!(screen.contains("Peaceful Parlor"), "{screen}");
    assert_eq!(screen.matches("│50104").count(), 2, "{screen}");
}

#[test]
fn displays_individual_and_broadcast_robot_instruction_products() {
    let folder = SimDir::new();
    folder.file(
        "input/day10-example.txt",
        include_str!("../../../input/day10-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('0');
    let screen = sim.screen();
    for text in ["Icy Expanse", "│48384", "│11424"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn displays_the_warehouse_location_and_item_count() {
    let folder = SimDir::new();
    folder.file(
        "input/day11-example.txt",
        include_str!("../../../input/day11-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('a');
    let screen = sim.screen();
    for text in ["Sprawling Warehouse", "│3545", "│40"] {
        assert!(screen.contains(text), "{screen}");
    }
}

#[test]
fn displays_the_recursive_workshop_crossing() {
    let folder = SimDir::new();
    folder.file(
        "input/day12-example.txt",
        include_str!("../../../input/day12-example.txt"),
    );
    let mut sim = start(folder);

    sim.key('b');
    let screen = sim.screen();
    for text in ["Unfathomable Workshop", "│59048"] {
        assert!(screen.contains(text), "{screen}");
    }
}
