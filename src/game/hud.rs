use engine::events::event::Events;
use engine::renderer::background_renderer::{UpdateHudSprite, UpdateHudText};
use engine::renderer::spritefont::Alignment;
use engine::renderer::spritefont::HorizontalAlignment::RIGHT;
use engine::renderer::spritefont::VerticalAlignment::MIDDLE;

pub fn setup_hud(
    events: &mut Events,
    score: &u32,
    bonus: &u32,
    metamultiplier: &u32,
    bonus_limit: &u32,
) {
    update_bonus(bonus, bonus_limit, events);
    update_metamultiplier(metamultiplier, events);
    update_score(score, events);
}

pub fn update_bonus(bonus: &u32, &bonus_limit: &u32, events: &mut Events) {
    update_bonus_sprite(13, bonus, &bonus_limit, "bonus_1", events);
}

pub fn update_metamultiplier(metamultiplier: &u32, events: &mut Events) {
    update_bonus_sprite(12, metamultiplier, &5, "bonus_blank", events);
}

fn update_bonus_sprite(
    x: i32,
    &bonus: &u32,
    bonus_limit: &u32,
    no_bonus_sprite: &'static str,
    events: &mut Events,
) {
    let sprite = match bonus_limit {
        5 => match bonus {
            1 => no_bonus_sprite,
            2 => "bonus_2",
            3 => "bonus_3",
            4 => "bonus_4",
            5 => "bonus_5",
            _otherwise => "error",
        }
        .to_string(),
        10 => match bonus {
            1 => "bonus_1_10",
            2 => "bonus_2_10",
            3 => "bonus_3_10",
            4 => "bonus_4_10",
            5 => "bonus_5_10",
            6 => "bonus_6_10",
            7 => "bonus_7_10",
            8 => "bonus_8_10",
            9 => "bonus_9_10",
            10 => "bonus_10_10",
            _otherwise => "error",
        }
        .to_string(),
        _otherwise => "error".to_string(),
    };

    events.fire(UpdateHudSprite {
        x: x * 12,
        y: 17 * 12,
        sprite,
    })
}

pub fn update_score(score: &u32, events: &mut Events) {
    events.fire(UpdateHudSprite {
        x: 14 * 12,
        y: 17 * 12,
        sprite: "score_left".to_string(),
    });
    events.fire(UpdateHudSprite {
        x: 15 * 12,
        y: 17 * 12,
        sprite: "score_mid".to_string(),
    });
    events.fire(UpdateHudSprite {
        x: 16 * 12,
        y: 17 * 12,
        sprite: "score_mid".to_string(),
    });
    events.fire(UpdateHudSprite {
        x: 17 * 12,
        y: 17 * 12,
        sprite: "score_right".to_string(),
    });

    events.fire(UpdateHudText {
        x: 18 * 12 - 3,
        y: 17 * 12 + 6,
        font: "Spritefont_Medium",
        text: simplify(score),
        alignment: Alignment::aligned(RIGHT, MIDDLE),
    });
}

fn simplify(score: &u32) -> String {
    if score <= &99_999 {
        score.to_string()
    } else if score <= &9_999_999 {
        (score / 1_000).to_string() + "k"
    } else if score <= &99_999_999 {
        format!("{:.1}m", *score as f64 / 1_000_000.0)
    } else {
        (score / 1_000_000).to_string() + "m"
    }
}
