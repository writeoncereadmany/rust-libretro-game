use std::time::Duration;
use crate::game::game::{ApplyMetamultiplierIncrease, ApplyMultiplierIncrease, BuyDouble, BuyExtend, BuyMetamultiplier, Buyable, DoubleLimit, DoubleScore, Game, IncreaseMetamultiplier, IncreaseMultiplier, Pay, ResetMultiplier, Score, UpdateScore};
use engine::events::event::{Event, Events};
use crate::entities::failureballs::SpawnFailureBall;
use crate::entities::radial::SpawnBonusBalls;
use crate::game::hud;
use crate::game::hud::{update_bonus, update_metamultiplier};

pub fn score(game: &mut Game, event: &Event, events: &mut Events)
{
    event.apply(|Score(score)| {
        game.score += score * game.bonus * game.metamultiplier;
        events.fire(UpdateScore(game.score))
    });

    event.apply(|DoubleScore()| {
        game.score += game.score;
        events.fire(UpdateScore(game.score))
    });

    event.apply(|Pay(cost)| {
        game.score -= cost;
        events.fire(UpdateScore(game.score));
    });

    event.apply(|UpdateScore(score)| {
        hud::update_score(score, events);
    });

    event.apply(|DoubleLimit()| {
        game.bonus_limit = 10;
    });

    event.apply(|IncreaseMultiplier()| {
        if game.bonus_limit == 5
        {
            match game.bonus {
                1 => events.fire(SpawnBonusBalls(140.0, 188.0, vec!["small_ball_red"], 5)),
                2 => events.fire(SpawnBonusBalls(142.0, 191.0, vec!["small_ball_orange"], 5)),
                3 => events.fire(SpawnBonusBalls(144.0, 194.0, vec!["small_ball_yellow"], 5)),
                4 => events.fire(SpawnBonusBalls(144.0, 197.0, vec!["small_ball_green"], 5)),
                _ => {}
            }
        }
        else {
            match game.bonus {
                1 => events.fire(SpawnBonusBalls(140.0, 188.0, vec!["small_ball_red"], 5)),
                2 => events.fire(SpawnBonusBalls(140.0, 191.0, vec!["small_ball_orange"], 5)),
                3 => events.fire(SpawnBonusBalls(144.0, 191.0, vec!["small_ball_orange"], 5)),
                4 => events.fire(SpawnBonusBalls(140.0, 194.0, vec!["small_ball_yellow"], 5)),
                5 => events.fire(SpawnBonusBalls(144.0, 194.0, vec!["small_ball_yellow"], 5)),
                6 => events.fire(SpawnBonusBalls(148.0, 194.0, vec!["small_ball_yellow"], 5)),
                7 => events.fire(SpawnBonusBalls(140.0, 197.0, vec!["small_ball_green"], 5)),
                8 => events.fire(SpawnBonusBalls(144.0, 197.0, vec!["small_ball_green"], 5)),
                9 => events.fire(SpawnBonusBalls(148.0, 197.0, vec!["small_ball_green"], 5)),
                _ => {}
            }
        }
        events.schedule("Game", Duration::from_secs_f64(1.0), ApplyMultiplierIncrease());
    });

    event.apply(|IncreaseMetamultiplier()| {
        {
            match game.metamultiplier {
                1 => events.fire(SpawnBonusBalls(128.0, 188.0, vec!["small_ball_red"], 5)),
                2 => events.fire(SpawnBonusBalls(130.0, 191.0, vec!["small_ball_orange"], 5)),
                3 => events.fire(SpawnBonusBalls(132.0, 194.0, vec!["small_ball_yellow"], 5)),
                4 => events.fire(SpawnBonusBalls(132.0, 197.0, vec!["small_ball_green"], 5)),
                _ => {}
            }
        }
        events.schedule("Game", Duration::from_secs_f64(1.0), ApplyMetamultiplierIncrease());
    });

    event.apply(|ApplyMultiplierIncrease()| {
        set_bonus(game, (game.bonus + 1).clamp(1, game.bonus_limit), events);
    });

    event.apply(|ResetMultiplier()| {
        drop_miniballs(game.bonus, game.bonus_limit, events);
        set_bonus(game, 1, events);
    });

    event.apply(|ApplyMetamultiplierIncrease()| {
        set_metamultiplier(game, (game.metamultiplier + 1).clamp(1, 5), events);
    });

    event.apply(|BuyMetamultiplier()| {
        buy(game.bonus, game.bonus_limit, &Buyable::Metamultiplier, events);
    });

    event.apply(|BuyDouble()| {
        buy(game.bonus, game.bonus_limit, &Buyable::Double, events);
    });

    event.apply(|BuyExtend()| {
        buy(game.bonus, game.bonus_limit, &Buyable::Extend, events);
    });

}

pub fn buy(bonus: u32, bonus_limit: u32, buyable: &Buyable, events: &mut Events) {
    if bonus == bonus_limit {
        match buyable {
            Buyable::Double => events.fire(DoubleScore()),
            Buyable::Metamultiplier => {
                events.fire(IncreaseMetamultiplier());
            },
            Buyable::Extend => if bonus_limit == 5 {
                events.fire(DoubleLimit())
            } else {
                events.fire(IncreaseMetamultiplier());
                events.fire(DoubleScore());
            }
        }
    }
    else {
        match bonus {
            2 => events.fire(Score(100)),
            3 => events.fire(Score(250)),
            4 => events.fire(Score(500)),
            5 => events.fire(Score(1000)),
            6 => events.fire(Score(2000)),
            7 => events.fire(Score(3000)),
            8 => events.fire(Score(4000)),
            9 => events.fire(Score(5000)),
            _otherwise => events.fire(Score(10))
        }
    }
    events.fire(ResetMultiplier());
}

fn set_bonus(game: &mut Game, bonus: u32, events: &mut Events) {
    game.bonus = bonus;
    update_bonus(&game.bonus, &game.bonus_limit, events);
}

fn set_metamultiplier(game: &mut Game, metamultiplier: u32, events: &mut Events) {
    game.metamultiplier = metamultiplier;
    update_metamultiplier(&game.metamultiplier, events);
}

fn drop_miniballs(bonus: u32, bonus_limit: u32, events: &mut Events) {
    if bonus_limit == 5 {
        if bonus > 1 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_red".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 188.0) });
            }
        }
        if bonus > 2 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_orange".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (142.0, 191.0) });
            }
        }
        if bonus > 3 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 194.0) });
            }
        }
        if bonus > 4 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 197.0) });
            }
        }
    }
    else {
        if bonus > 1 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_red".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 188.0) });
            }
        }
        if bonus > 2 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_orange".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 191.0) });
            }
        }
        if bonus > 3 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_orange".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 191.0) });
            }
        }
        if bonus > 4 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 194.0) });
            }
        }
        if bonus > 5 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 194.0) });
            }
        }
        if bonus > 6 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (148.0, 194.0) });
            }
        }
        if bonus > 7 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 197.0) });
            }
        }
        if bonus > 8 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 197.0) });
            }
        }
        if bonus > 9 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (148.0, 197.0) });
            }
        }
    }
}
