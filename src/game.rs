use crate::battle::{Battle, Cast, Hero, Point, Slot, Style, Team};

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub movement: Point,
    pub aim: Point,
    pub held: [bool; 4],
    pub tapped: [bool; 4],
    pub confirm: bool,
    pub back: bool,
    pub pause: bool,
    pub left: bool,
    pub right: bool,
    pub previous_target: bool,
    pub next_target: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Home,
    Draft,
    Battle,
    Paused,
    Result,
}

pub struct Game {
    pub screen: Screen,
    pub selected: Hero,
    pub battle: Battle,
    pub aiming: Option<Cast>,
    pub notice: Option<(&'static str, f32)>,
    pub camera_x: f32,
    pub camera_y: f32,
    pub show_model: bool,
    pub model_yaw: f32,
    pub model_zoom: f32,
    pub animation: f32,
    pub quit: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            screen: Screen::Home,
            selected: Hero::Kite,
            battle: Battle::new(Hero::Kite),
            aiming: None,
            notice: None,
            camera_x: -43.,
            camera_y: 0.,
            show_model: false,
            model_yaw: 0.,
            model_zoom: 0.65,
            animation: 0.,
            quit: false,
        }
    }
}

impl Game {
    pub fn step(&mut self, dt: f32, input: Controls) {
        self.animation += dt;
        match self.screen {
            Screen::Home => {
                if input.confirm {
                    self.screen = Screen::Draft;
                }
                if input.back {
                    self.quit = true;
                }
            }
            Screen::Draft => {
                if input.next_target {
                    self.show_model = !self.show_model;
                }
                if self.show_model {
                    self.model_yaw = (self.model_yaw + input.aim.0 * dt * 105.) % 360.;
                    self.model_zoom = (self.model_zoom - input.aim.1 * dt).clamp(0., 1.);
                }
                if input.left || input.right {
                    self.selected = self.selected.other();
                    self.model_yaw = 0.;
                }
                if input.back {
                    self.screen = Screen::Home;
                } else if input.confirm {
                    self.battle = Battle::new(self.selected);
                    self.notice = None;
                    self.camera_x = -43.;
                    self.camera_y = 0.;
                    self.screen = Screen::Battle;
                }
            }
            Screen::Battle => self.fight(dt, input),
            Screen::Paused => {
                if input.back {
                    self.screen = Screen::Draft;
                } else if input.confirm || input.pause {
                    self.screen = Screen::Battle;
                }
            }
            Screen::Result => {
                if input.confirm {
                    self.screen = Screen::Draft;
                } else if input.back {
                    self.screen = Screen::Home;
                }
            }
        }
    }

    pub fn suspend(&mut self) {
        self.aiming = None;
        if self.screen == Screen::Battle {
            self.screen = Screen::Paused;
        }
    }

    fn fight(&mut self, dt: f32, input: Controls) {
        if input.pause {
            self.suspend();
            return;
        }
        if let Some((text, time)) = self.notice {
            self.notice = (time > dt).then_some((text, time - dt));
        }
        self.battle.tick(dt);
        if self.battle.outcome.is_some() {
            self.aiming = None;
            self.screen = Screen::Result;
            return;
        }
        self.battle.move_player(dt, input.movement, input.aim);
        let actor = self.battle.fighters[0];
        let look = self.aiming.map_or(1.8, |cast| cast.direction.0 * 3.);
        let focus = (actor.pos.0 + look).clamp(-43., 43.);
        self.camera_x += (focus - self.camera_x) * (dt * 9.).min(1.);
        self.camera_x = self.camera_x.clamp(actor.pos.0 - 10., actor.pos.0 + 10.);
        let focus_y = actor.pos.1 + self.aiming.map_or(0., |cast| cast.direction.1 * 3.5);
        self.camera_y += (focus_y.clamp(-28., 28.) - self.camera_y) * (dt * 9.).min(1.);
        self.camera_y = self.camera_y.clamp(actor.pos.1 - 6., actor.pos.1 + 6.);
        if actor.hp <= 0. || input.back {
            self.aiming = None;
            return;
        }

        if let Some(mut cast) = self.aiming.take() {
            let skill = actor.hero.skill(cast.slot);
            if input.held[cast.slot as usize] && input.aim.len() > 0.15 {
                cast.direction = input.aim.unit();
                if skill.style == Style::Lock {
                    cast.target = self.battle.select(
                        Team::Blue,
                        actor.pos,
                        skill.range,
                        Some(cast.direction),
                        cast.target,
                    );
                }
            } else if skill.style == Style::Lock
                && cast
                    .target
                    .is_some_and(|id| !self.battle.can_lock(0, cast.slot, id))
            {
                cast.target = None;
            }
            if input.held[cast.slot as usize]
                && skill.style == Style::Lock
                && (input.previous_target || input.next_target)
            {
                let step = if input.previous_target { -1 } else { 1 };
                cast.target = self
                    .battle
                    .cycle_target(actor.pos, skill.range, cast.target, step);
            }
            if input.held[cast.slot as usize] {
                self.aiming = Some(cast);
            } else {
                self.release_cast(cast);
            }
            return;
        }

        for slot in [Slot::Ultimate, Slot::Second, Slot::First] {
            if !input.tapped[slot as usize] {
                continue;
            }
            if actor.cooldown[slot as usize] > 0. {
                self.notice = Some(("Skill recharging", 0.8));
                return;
            }
            let cast = self.new_cast(slot, input.aim);
            if input.held[slot as usize] {
                self.aiming = Some(cast);
            } else {
                self.release_cast(cast);
            }
            return;
        }

        if (input.held[0] || input.tapped[0]) && actor.cooldown[0] <= 0. {
            let cast = self.new_cast(Slot::Attack, input.aim);
            self.battle.cast(0, cast);
        }
    }

    fn new_cast(&self, slot: Slot, aim: Point) -> Cast {
        let actor = self.battle.fighters[0];
        let skill = actor.hero.skill(slot);
        let explicit = (aim.len() > 0.15).then(|| aim.unit());
        let direction = explicit.unwrap_or(actor.facing);
        let target = if skill.style == Style::Lock {
            self.battle
                .select(Team::Blue, actor.pos, skill.range, explicit, None)
        } else {
            None
        };
        Cast {
            slot,
            direction,
            target,
        }
    }

    fn release_cast(&mut self, cast: Cast) {
        if !self.battle.cast(0, cast) {
            self.notice = Some(("No target in range", 1.0));
        } else {
            self.notice = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{MATCH_SECONDS, Result, Target};

    fn begin() -> Game {
        let mut game = Game::default();
        let confirm = Controls {
            confirm: true,
            ..Controls::default()
        };
        game.step(0., confirm);
        assert!(game.screen == Screen::Draft);
        game.step(0., confirm);
        assert!(game.screen == Screen::Battle);
        game.battle.fighters[0].pos = Point(0., 0.);
        game.battle.fighters[2].pos = Point(7., -2.);
        game.battle.fighters[3].pos = Point(7., 2.);
        game
    }

    fn hold(slot: Slot, aim: Point) -> Controls {
        let mut input = Controls {
            aim,
            ..Controls::default()
        };
        input.held[slot as usize] = true;
        input.tapped[slot as usize] = true;
        input
    }

    #[test]
    fn run_one_way_and_fire_in_the_other_direction_on_release() {
        let mut game = begin();
        let mut input = hold(Slot::First, Point(7., -2.).unit());
        input.movement = Point(-1., 0.);
        let hp = game.battle.fighters[2].hp;
        game.step(0., input);
        input.tapped[1] = false;
        game.battle.move_player(0.08, input.movement, input.aim);
        assert!(game.battle.fighters[0].pos.0 < 0.);
        assert_eq!(game.battle.fighters[2].hp, hp);
        game.step(0., Controls::default());
        assert!(game.battle.fighters[2].hp < hp);
        assert!(game.battle.fighters[0].cooldown[1] > 0.);
    }

    #[test]
    fn lock_reroutes_to_the_highlighted_target_and_never_retargets_after_it_dies() {
        let mut game = begin();
        let hp = game.battle.fighters[3].hp;
        game.step(0., hold(Slot::Second, Point(7., -2.).unit()));
        assert_eq!(game.aiming.unwrap().target, Some(Target::Hero(2)));
        game.step(0., hold(Slot::Second, Point(7., 2.).unit()));
        assert_eq!(game.aiming.unwrap().target, Some(Target::Hero(3)));
        game.step(0., Controls::default());
        assert!(game.battle.fighters[3].hp < hp);
        game.battle.fighters[0].cooldown[2] = 0.;
        game.step(0., hold(Slot::Second, Point(7., -2.).unit()));
        let other_hp = game.battle.fighters[3].hp;
        game.battle.fighters[2].hp = 0.;
        game.battle.fighters[2].respawn = 8.;
        game.step(0., Controls::default());
        assert_eq!(game.battle.fighters[0].cooldown[2], 0.);
        assert_eq!(game.battle.fighters[3].hp, other_hp);
    }

    #[test]
    fn cancelling_and_pausing_abort_cast_without_spending_cooldown() {
        let mut game = begin();
        game.step(0., hold(Slot::First, Point(1., 0.)));
        let mut input = hold(Slot::First, Point(1., 0.));
        input.back = true;
        game.step(0., input);
        game.step(0., Controls::default());
        assert_eq!(game.battle.fighters[0].cooldown[1], 0.);
        game.step(0., hold(Slot::First, Point(1., 0.)));
        game.suspend();
        assert!(game.aiming.is_none() && game.screen == Screen::Paused);
    }

    #[test]
    fn shielded_core_cannot_be_locked_and_destroyed_core_finishes_match() {
        let mut game = begin();
        game.battle.fighters[0].pos = Point(39., 0.);
        let core = Target::Core(Team::Ember);
        assert!(!game.battle.can_lock(0, Slot::Attack, core));
        game.battle.gates[1][1] = 0.;
        assert!(game.battle.can_lock(0, Slot::Attack, core));
        game.battle.cores[1] = 1.;
        game.battle.cast(
            0,
            Cast {
                slot: Slot::Attack,
                direction: Point(1., 0.),
                target: Some(core),
            },
        );
        game.step(0., Controls::default());
        assert_eq!(game.battle.outcome, Some(Result::Win));
        assert!(game.screen == Screen::Result);
        game.step(
            0.,
            Controls {
                confirm: true,
                ..Controls::default()
            },
        );
        assert!(game.screen == Screen::Draft);
    }

    #[test]
    fn either_draft_choice_starts_a_match_that_reaches_results() {
        for hero in Hero::ALL {
            let mut game = Game::default();
            let confirm = Controls {
                confirm: true,
                ..Controls::default()
            };
            game.step(0., confirm);
            game.selected = hero;
            game.step(0., confirm);
            for _ in 0..((MATCH_SECONDS + 1.) * 20.) as u32 {
                game.step(0.05, Controls::default());
                assert!(game.battle.minions.len() <= 90);
                if game.screen == Screen::Result {
                    break;
                }
            }
            assert!(game.battle.outcome.is_some());
        }
    }
}
