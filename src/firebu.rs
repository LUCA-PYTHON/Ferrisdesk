// Firebu, das Maskottchen von Ferrisdesk.
pub const COLUMNS: usize = 8;
pub const ROWS: usize = 12;
pub const BLINK_AFTER: f64 = 4.0;
pub const SLEEP_AFTER: f64 = 120.0;
const LOVE_CLICKS: usize = 3;
const LOVE_WINDOW: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Idle = 0,
    Blink = 1,
    Wave = 2,
    Happy = 3,
    Think = 4,
    Error = 5,
    Sleep = 6,
    Dance = 7,
    Love = 8,
    Boost = 9,
    Shock = 10,
    Bye = 11,
}

impl Pose {
    pub fn row(self) -> usize {
        self as usize
    }

    pub fn looping(self) -> bool {
        matches!(self, Pose::Idle | Pose::Think | Pose::Sleep)
    }

    pub fn fps(self) -> f64 {
        match self {
            Pose::Sleep => 5.0,
            Pose::Think | Pose::Love => 8.0,
            Pose::Boost | Pose::Bye => 10.0,
            _ => 12.0,
        }
    }

    pub fn repeats(self) -> usize {
        match self {
            Pose::Dance => 3,
            Pose::Love => 2,
            _ => 1,
        }
    }

    pub fn duration(self) -> f64 {
        (COLUMNS * self.repeats()) as f64 / self.fps()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    CommandOk,
    CommandFailed,
    ThemeChanged,
    Deleted,
    TurnedOn,
    TurnedOff,
}

pub struct Firebu {
    pose: Pose,
    since: f64,
    last_activity: f64,
    clicks: Vec<f64>,
}

impl Firebu {
    pub fn new(now: f64) -> Firebu {
        Firebu {
            pose: Pose::Wave,
            since: now,
            last_activity: now,
            clicks: Vec::new(),
        }
    }

    pub fn pose(&self) -> Pose {
        self.pose
    }

    pub fn set(&mut self, pose: Pose, now: f64) {
        self.pose = pose;
        self.since = now;
    }

    pub fn frame(&self, now: f64) -> usize {
        let played = ((now - self.since).max(0.0) * self.pose.fps()) as usize;
        if self.pose.looping() {
            played % COLUMNS
        } else {
            played.min(COLUMNS * self.pose.repeats() - 1) % COLUMNS
        }
    }

    pub fn update(&mut self, now: f64) {
        if self.pose == Pose::Bye {
            return;
        }

        if !self.pose.looping() && now - self.since >= self.pose.duration() {
            self.set(Pose::Idle, now);
            return;
        }

        if self.pose == Pose::Idle {
            if now - self.last_activity >= SLEEP_AFTER {
                self.set(Pose::Sleep, now);
            } else if now - self.since >= BLINK_AFTER {
                self.set(Pose::Blink, now);
            }
        }
    }

    pub fn activity(&mut self, now: f64) {
        self.last_activity = now;
        if self.pose == Pose::Sleep {
            self.set(Pose::Blink, now);
        }
    }

    pub fn react(&mut self, event: Event, now: f64) {
        self.last_activity = now;
        let pose = match event {
            Event::CommandOk => Pose::Happy,
            Event::CommandFailed => Pose::Error,
            Event::ThemeChanged => Pose::Dance,
            Event::Deleted => Pose::Shock,
            Event::TurnedOn => Pose::Boost,
            Event::TurnedOff => Pose::Bye,
        };
        self.set(pose, now);
    }

    pub fn poke(&mut self, now: f64) {
        self.last_activity = now;
        self.clicks.retain(|time| now - time < LOVE_WINDOW);
        self.clicks.push(now);
        if self.clicks.len() >= LOVE_CLICKS {
            self.clicks.clear();
            self.set(Pose::Love, now);
        } else if self.pose != Pose::Love {
            self.set(Pose::Happy, now);
        }
    }

    pub fn goodbye_done(&self, now: f64) -> bool {
        self.pose == Pose::Bye && now - self.since >= Pose::Bye.duration()
    }
}
