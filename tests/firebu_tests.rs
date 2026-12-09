use ferrisdesk::firebu::{BLINK_AFTER, COLUMNS, Event, Firebu, Pose, SLEEP_AFTER};

fn idle_firebu() -> Firebu {
    let mut firebu = Firebu::new(0.0);
    firebu.set(Pose::Idle, 0.0);
    firebu
}

#[test]
fn every_event_has_its_pose() {
    let cases = [
        (Event::CommandOk, Pose::Happy),
        (Event::CommandFailed, Pose::Error),
        (Event::ThemeChanged, Pose::Dance),
        (Event::Deleted, Pose::Shock),
        (Event::TurnedOn, Pose::Boost),
        (Event::TurnedOff, Pose::Bye),
    ];
    for (event, pose) in cases {
        let mut firebu = idle_firebu();
        firebu.react(event, 1.0);
        assert_eq!(firebu.pose(), pose, "{:?}", event);
    }
}

#[test]
fn reaction_ends_after_its_duration() {
    let mut firebu = idle_firebu();
    firebu.react(Event::CommandOk, 10.0);
    firebu.update(10.0 + Pose::Happy.duration() - 0.01);
    assert_eq!(firebu.pose(), Pose::Happy, "zu früh beendet");
    firebu.update(10.0 + Pose::Happy.duration() + 0.001);
    assert_eq!(firebu.pose(), Pose::Idle);
}

#[test]
fn think_keeps_going_until_set_again() {
    let mut firebu = idle_firebu();
    firebu.set(Pose::Think, 0.0);
    firebu.update(1000.0);
    assert_eq!(firebu.pose(), Pose::Think);
}

#[test]
fn blinks_after_a_while() {
    let mut firebu = idle_firebu();
    firebu.update(BLINK_AFTER - 0.1);
    assert_eq!(firebu.pose(), Pose::Idle);
    firebu.update(BLINK_AFTER);
    assert_eq!(firebu.pose(), Pose::Blink);
}

#[test]
fn falls_asleep_and_wakes_up() {
    let mut firebu = idle_firebu();
    let mut now = 0.0;
    while now < SLEEP_AFTER + 5.0 {
        firebu.update(now);
        now += 0.5;
    }
    assert_eq!(firebu.pose(), Pose::Sleep);
    firebu.activity(now);
    assert_ne!(firebu.pose(), Pose::Sleep);
}

#[test]
fn one_poke_is_happy_three_fast_pokes_are_love() {
    let mut firebu = idle_firebu();
    firebu.poke(1.0);
    assert_eq!(firebu.pose(), Pose::Happy);
    firebu.poke(1.2);
    firebu.poke(1.4);
    assert_eq!(firebu.pose(), Pose::Love);
}

#[test]
fn bye_stays_and_is_done_after_its_duration() {
    let mut firebu = idle_firebu();
    firebu.react(Event::TurnedOff, 5.0);
    assert!(!firebu.goodbye_done(5.0));
    firebu.update(100.0);
    assert_eq!(firebu.pose(), Pose::Bye, "Bye darf nicht zu Idle werden");
    assert!(firebu.goodbye_done(5.0 + Pose::Bye.duration() + 0.001));
}

#[test]
fn frame_never_leaves_the_picture() {
    let poses = [
        Pose::Idle,
        Pose::Blink,
        Pose::Wave,
        Pose::Happy,
        Pose::Think,
        Pose::Error,
        Pose::Sleep,
        Pose::Dance,
        Pose::Love,
        Pose::Boost,
        Pose::Shock,
        Pose::Bye,
    ];
    for pose in poses {
        let mut firebu = Firebu::new(0.0);
        firebu.set(pose, 0.0);
        let mut now = -1.0;
        while now < 20.0 {
            assert!(firebu.frame(now) < COLUMNS, "{:?} bei {}", pose, now);
            now += 0.01;
        }
    }
}
