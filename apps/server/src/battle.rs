//! The rules of creature battles (#258): a pure, deterministic engine.
//!
//! Both sides pick an action at the same time and [`resolve_turn`] works out
//! what happens. The same state and actions always give the same events: the
//! only chance comes from the battle's seed and the turn number. Nothing here
//! knows whether the other side is a dungeon or a person, so PvE uses
//! [`choose_action`] for side 1 and a duel later asks a second person instead.
//!
//! Damage grows with the square of attack, so levels matter a lot: a creature
//! ten levels below its foe needs several times as many hits, and the way
//! forward in a dungeon is to level creatures through daily quests.

use serde::{Deserialize, Serialize};

use crate::protocol::battle::{
    Action, BURST_COOLDOWN, BattleEvent, BattleSide, Effect, EventKind, FOCUS_MAX, Fighter,
    Outcome, TURN_LIMIT,
};
use crate::protocol::quest::{Element, Stats};

/// Power of each hit, in tenths of a plain strike.
const STRIKE_POWER: u64 = 10;
const BURST_POWER: u64 = 15;
const HEART_POWER: u64 = 24;

/// The whole state of a battle, as storage keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleState {
    pub sides: [BattleSide; 2],
    /// The number of the next turn, from 0.
    pub turn: u32,
    /// Where the battle's chance comes from. Never sent to a client.
    pub seed: u64,
    pub outcome: Option<Outcome>,
}

impl Fighter {
    /// A creature ready to fight with `stats` at `level`. Health in battle is
    /// twice the health stat, and a boss has two and a half times that.
    pub fn new(species: &str, element: Element, level: u32, stats: Stats, boss: bool) -> Self {
        let mut max_health = stats.health.max(1) * 2;
        if boss {
            max_health = max_health * 5 / 2;
        }
        Self {
            species: species.to_owned(),
            element,
            level,
            boss,
            health: max_health,
            max_health,
            attack: stats.attack.max(1),
            defense: stats.defense,
            speed: stats.speed,
            focus: 0,
            cooldown: 0,
            braced_last: false,
        }
    }
}

impl BattleState {
    /// A battle between two teams, each with its first creature in front.
    pub fn new(mine: Vec<Fighter>, theirs: Vec<Fighter>, seed: u64) -> Self {
        Self {
            sides: [
                BattleSide {
                    active: 0,
                    fighters: mine,
                },
                BattleSide {
                    active: 0,
                    fighters: theirs,
                },
            ],
            turn: 0,
            seed,
            outcome: None,
        }
    }

    /// The creature in front on `side`.
    pub fn active(&self, side: usize) -> &Fighter {
        let s = &self.sides[side];
        &s.fighters[s.active as usize]
    }

    /// The state with the two sides swapped, as the other side sees it.
    pub fn flipped(&self) -> Self {
        let [a, b] = self.sides.clone();
        Self {
            sides: [b, a],
            outcome: self.outcome.map(|o| match o {
                Outcome::Won => Outcome::Lost,
                Outcome::Lost => Outcome::Won,
                other => other,
            }),
            ..self.clone()
        }
    }
}

/// Whether `side` may take `action` now.
pub fn allowed(state: &BattleState, side: usize, action: Action) -> bool {
    if state.outcome.is_some() {
        return false;
    }
    let me = state.active(side);
    match action {
        Action::Strike | Action::Brace => true,
        Action::Burst => me.cooldown == 0,
        Action::Heart => me.focus >= FOCUS_MAX,
        Action::Swap { to } => {
            let s = &state.sides[side];
            to != s.active && s.fighters.get(to as usize).is_some_and(|f| !f.fainted())
        }
    }
}

/// How an element fares against another: fire beats plant, plant beats water,
/// water beats fire.
pub fn effect(attacker: Element, defender: Element) -> Option<Effect> {
    let beats = |a: Element| match a {
        Element::Fire => Element::Plant,
        Element::Plant => Element::Water,
        Element::Water => Element::Fire,
    };
    if beats(attacker) == defender {
        Some(Effect::Strong)
    } else if beats(defender) == attacker {
        Some(Effect::Weak)
    } else {
        None
    }
}

/// A small, fixed random number generator (SplitMix64), so that a battle plays
/// the same on every machine and every version of the libraries.
struct Dice(u64);

impl Dice {
    fn for_turn(seed: u64, turn: u32, salt: u64) -> Self {
        Self(seed ^ (u64::from(turn) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A whole number from `low` to `high`, both included.
    fn between(&mut self, low: u64, high: u64) -> u64 {
        low + self.next() % (high - low + 1)
    }
}

/// The damage of a hit of `power` and whether the element changed it, before
/// a brace. Always at least 1.
fn damage(
    attacker: &Fighter,
    defender: &Fighter,
    power: u64,
    spread: u64,
) -> (u32, Option<Effect>) {
    let a = u64::from(attacker.attack.max(1));
    let d = u64::from(defender.defense);
    // power/10 · 2a² / (a + d), then the element and a spread of 90–110 %.
    let mut value = power * 2 * a * a * spread / (10 * (a + d) * 100);
    let effect = if power == STRIKE_POWER {
        None
    } else {
        effect(attacker.element, defender.element)
    };
    value = match effect {
        Some(Effect::Strong) => value * 3 / 2,
        Some(Effect::Weak) => value * 2 / 3,
        None => value,
    };
    (u32::try_from(value).unwrap_or(u32::MAX).max(1), effect)
}

/// Plays one turn: `actions[0]` for side 0 and `actions[1]` for side 1. An
/// action that is not allowed counts as a strike. Returns what happened, in
/// order; a battle that is over does not change.
pub fn resolve_turn(state: &mut BattleState, actions: [Action; 2]) -> Vec<BattleEvent> {
    let mut events = Vec::new();
    if state.outcome.is_some() {
        return events;
    }
    let actions = [0, 1].map(|side| {
        if allowed(state, side, actions[side]) {
            actions[side]
        } else {
            Action::Strike
        }
    });
    let mut dice = Dice::for_turn(state.seed, state.turn, 0);

    // Swaps come first.
    for side in 0..2 {
        if let Action::Swap { to } = actions[side] {
            let s = &mut state.sides[side];
            s.fighters[s.active as usize].braced_last = false;
            s.active = to;
            events.push(event(EventKind::Swap, side, to));
        }
    }

    // Then braces, which hold for the whole turn.
    let mut braced = [false, false];
    for side in 0..2 {
        if actions[side] == Action::Brace {
            let s = &mut state.sides[side];
            let me = &mut s.fighters[s.active as usize];
            braced[side] = !me.braced_last;
            if braced[side] {
                me.focus = (me.focus + 2).min(FOCUS_MAX);
            }
            events.push(BattleEvent {
                braced: braced[side],
                ..event(EventKind::Brace, side, s.active)
            });
        }
    }

    // Then the hits, the faster creature first; a tie is settled by the dice.
    let speed = [state.active(0).speed, state.active(1).speed];
    let coin = dice.next() & 1 == 0;
    let order = if speed[0] > speed[1] || (speed[0] == speed[1] && coin) {
        [0, 1]
    } else {
        [1, 0]
    };
    for side in order {
        let (kind, power) = match actions[side] {
            Action::Strike => (EventKind::Strike, STRIKE_POWER),
            Action::Burst => (EventKind::Burst, BURST_POWER),
            Action::Heart => (EventKind::Heart, HEART_POWER),
            Action::Brace | Action::Swap { .. } => continue,
        };
        let other = 1 - side;
        if state.active(side).fainted() || state.active(other).fainted() {
            continue;
        }
        let (mut dealt, effect) = damage(
            state.active(side),
            state.active(other),
            power,
            dice.between(90, 110),
        );
        let halved = braced[other] && kind != EventKind::Heart;
        if halved {
            dealt = (dealt / 2).max(1);
        }
        let attacker = state.sides[side].active;
        let target = state.sides[other].active;
        {
            let s = &mut state.sides[side];
            let me = &mut s.fighters[attacker as usize];
            match kind {
                EventKind::Strike => me.focus = (me.focus + 1).min(FOCUS_MAX),
                EventKind::Burst => me.cooldown = BURST_COOLDOWN + 1,
                EventKind::Heart => me.focus = 0,
                _ => {}
            }
        }
        let hit = &mut state.sides[other].fighters[target as usize];
        hit.health = hit.health.saturating_sub(dealt);
        let health_after = hit.health;
        events.push(BattleEvent {
            target: Some(target),
            damage: dealt,
            effect,
            braced: halved,
            health_after,
            ..event(kind, side, attacker)
        });
        if health_after == 0 {
            events.push(event(EventKind::Faint, other, target));
        }
    }

    // The end of the turn: rest, remember braces, send in the next creature.
    for side in 0..2 {
        let s = &mut state.sides[side];
        let active = s.active as usize;
        for (i, f) in s.fighters.iter_mut().enumerate() {
            f.cooldown = f.cooldown.saturating_sub(1);
            if i == active {
                f.braced_last = actions[side] == Action::Brace;
            }
        }
    }
    let mut out = [false, false];
    for side in 0..2 {
        let s = &mut state.sides[side];
        if !s.fighters[s.active as usize].fainted() {
            continue;
        }
        match s.fighters.iter().position(|f| !f.fainted()) {
            Some(next) => {
                s.active = u32::try_from(next).unwrap_or(0);
                events.push(event(EventKind::SendIn, side, s.active));
            }
            None => out[side] = true,
        }
    }
    state.turn += 1;
    state.outcome = match out {
        [true, true] => Some(Outcome::Draw),
        [false, true] => Some(Outcome::Won),
        [true, false] => Some(Outcome::Lost),
        [false, false] if state.turn >= TURN_LIMIT => Some(Outcome::Draw),
        [false, false] => None,
    };
    events
}

fn event(kind: EventKind, side: usize, fighter: u32) -> BattleEvent {
    BattleEvent {
        kind,
        side: u32::try_from(side).unwrap_or(0),
        fighter,
        target: None,
        damage: 0,
        effect: None,
        braced: false,
        health_after: 0,
    }
}

/// What the computer does for `side` in PvE: a heart move when it can, a swap
/// away from a bad element match, a burst when it is ready, a brace when it is
/// hurt, and otherwise a strike, with a little chance in it so fights differ.
pub fn choose_action(state: &BattleState, side: usize) -> Action {
    let me = state.active(side);
    let foe = state.active(1 - side);
    let mut dice = Dice::for_turn(state.seed, state.turn, 0xD1CE + side as u64);
    if allowed(state, side, Action::Heart) {
        return Action::Heart;
    }
    if effect(foe.element, me.element) == Some(Effect::Strong) && dice.between(0, 2) > 0 {
        let s = &state.sides[side];
        let better = s.fighters.iter().enumerate().find(|(i, f)| {
            *i != s.active as usize
                && !f.fainted()
                && effect(foe.element, f.element) != Some(Effect::Strong)
        });
        if let Some((to, _)) = better {
            return Action::Swap {
                to: u32::try_from(to).unwrap_or(0),
            };
        }
    }
    if me.cooldown == 0 && effect(me.element, foe.element) != Some(Effect::Weak) {
        return Action::Burst;
    }
    let hurt = me.health * 100 < me.max_health * 35;
    if !me.braced_last && (hurt || dice.between(0, 5) == 0) {
        return Action::Brace;
    }
    Action::Strike
}

/// Plays a whole battle with the computer picking for both sides, as an
/// async duel does from two saved teams. A pure function of the teams and the
/// seed: the same input always gives the same state and events.
pub fn simulate(
    mine: Vec<Fighter>,
    theirs: Vec<Fighter>,
    seed: u64,
) -> (BattleState, Vec<BattleEvent>) {
    let mut state = BattleState::new(mine, theirs, seed);
    let mut events = Vec::new();
    while state.outcome.is_none() {
        let actions = [choose_action(&state, 0), choose_action(&state, 1)];
        events.extend(resolve_turn(&mut state, actions));
    }
    (state, events)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(health: u32, attack: u32, defense: u32, speed: u32) -> Stats {
        Stats {
            health,
            attack,
            defense,
            speed,
        }
    }

    fn mossling(level: u32) -> Fighter {
        let more = level - 1;
        Fighter::new(
            "mossling",
            Element::Plant,
            level,
            stats(14 + 2 * more, 8 + more, 12 + more, 6 + more),
            false,
        )
    }

    fn of(species: &str, element: Element, speed: u32) -> Fighter {
        Fighter::new(species, element, 5, stats(20, 12, 12, speed), false)
    }

    fn play(state: &mut BattleState, mine: impl Fn(&BattleState) -> Action) -> Vec<BattleEvent> {
        let mut all = Vec::new();
        while state.outcome.is_none() {
            let actions = [mine(state), choose_action(state, 1)];
            all.extend(resolve_turn(state, actions));
        }
        all
    }

    #[test]
    fn elements_go_in_a_circle() {
        assert_eq!(effect(Element::Fire, Element::Plant), Some(Effect::Strong));
        assert_eq!(effect(Element::Plant, Element::Water), Some(Effect::Strong));
        assert_eq!(effect(Element::Water, Element::Fire), Some(Effect::Strong));
        assert_eq!(effect(Element::Plant, Element::Fire), Some(Effect::Weak));
        assert_eq!(effect(Element::Fire, Element::Fire), None);
    }

    #[test]
    fn a_burst_of_a_strong_element_hits_harder_and_then_rests() {
        let mut state = BattleState::new(
            vec![of("a", Element::Fire, 10)],
            vec![of("b", Element::Plant, 1)],
            7,
        );
        let strike = resolve_turn(&mut state, [Action::Strike, Action::Brace])[1].clone();
        let mut fresh = BattleState::new(
            vec![of("a", Element::Fire, 10)],
            vec![of("b", Element::Plant, 1)],
            7,
        );
        let events = resolve_turn(&mut fresh, [Action::Burst, Action::Brace]);
        let burst = &events[1];
        assert_eq!(burst.kind, EventKind::Burst);
        assert_eq!(burst.effect, Some(Effect::Strong));
        assert!(burst.damage > strike.damage * 2, "{burst:?} {strike:?}");
        assert!(!allowed(&fresh, 0, Action::Burst));
        resolve_turn(&mut fresh, [Action::Strike, Action::Strike]);
        assert!(!allowed(&fresh, 0, Action::Burst));
        resolve_turn(&mut fresh, [Action::Strike, Action::Strike]);
        assert!(allowed(&fresh, 0, Action::Burst));
    }

    #[test]
    fn a_brace_halves_a_hit_but_not_twice_in_a_row() {
        let new = || {
            BattleState::new(
                vec![of("a", Element::Fire, 10)],
                vec![of("b", Element::Fire, 1)],
                3,
            )
        };
        let open = resolve_turn(&mut new(), [Action::Strike, Action::Strike])[0].damage;
        let mut state = new();
        let events = resolve_turn(&mut state, [Action::Strike, Action::Brace]);
        assert!(events[0].braced);
        assert!(events[1].braced);
        assert!(events[1].damage <= open / 2 + 1);
        assert_eq!(state.active(1).focus, 2);
        let again = resolve_turn(&mut state, [Action::Strike, Action::Brace]);
        assert!(!again[0].braced, "the second brace does nothing");
        assert!(!again[1].braced);
        assert_eq!(state.active(1).focus, 2);
    }

    #[test]
    fn a_heart_move_needs_full_focus_and_goes_through_a_brace() {
        let mut state = BattleState::new(
            vec![of("a", Element::Fire, 10)],
            vec![Fighter::new(
                "b",
                Element::Fire,
                5,
                stats(200, 1, 12, 1),
                false,
            )],
            1,
        );
        assert!(!allowed(&state, 0, Action::Heart));
        for _ in 0..3 {
            resolve_turn(&mut state, [Action::Strike, Action::Strike]);
        }
        assert_eq!(state.active(0).focus, FOCUS_MAX);
        let events = resolve_turn(&mut state, [Action::Heart, Action::Brace]);
        let heart = events.iter().find(|e| e.kind == EventKind::Heart).unwrap();
        assert!(!heart.braced);
        assert_eq!(state.active(0).focus, 0);
    }

    #[test]
    fn an_action_that_is_not_allowed_is_a_strike() {
        let mut state = BattleState::new(
            vec![of("a", Element::Fire, 10)],
            vec![of("b", Element::Fire, 1)],
            1,
        );
        let events = resolve_turn(&mut state, [Action::Heart, Action::Swap { to: 4 }]);
        assert_eq!(events[0].kind, EventKind::Strike);
        assert_eq!(events[1].kind, EventKind::Strike);
    }

    #[test]
    fn swaps_come_before_hits_and_the_new_creature_takes_the_hit() {
        let mut state = BattleState::new(
            vec![of("a", Element::Plant, 1), of("c", Element::Water, 1)],
            vec![of("b", Element::Fire, 10)],
            1,
        );
        let events = resolve_turn(&mut state, [Action::Swap { to: 1 }, Action::Burst]);
        assert_eq!(events[0].kind, EventKind::Swap);
        assert_eq!(events[1].target, Some(1));
        assert_eq!(events[1].effect, Some(Effect::Weak));
        assert_eq!(state.sides[0].active, 1);
    }

    #[test]
    fn the_faster_creature_hits_first() {
        let mut state = BattleState::new(
            vec![of("slow", Element::Fire, 1)],
            vec![of("fast", Element::Fire, 9)],
            1,
        );
        let events = resolve_turn(&mut state, [Action::Strike, Action::Strike]);
        assert_eq!(events[0].side, 1);
    }

    #[test]
    fn the_next_creature_comes_in_and_the_last_faint_ends_it() {
        let weak = || Fighter::new("w", Element::Fire, 1, stats(1, 1, 0, 1), false);
        let mut state = BattleState::new(vec![of("a", Element::Fire, 10)], vec![weak(), weak()], 1);
        let events = resolve_turn(&mut state, [Action::Strike, Action::Strike]);
        let kinds: Vec<_> = events.iter().map(|e| e.kind).collect();
        assert_eq!(
            kinds,
            [EventKind::Strike, EventKind::Faint, EventKind::SendIn]
        );
        assert_eq!(state.sides[1].active, 1);
        assert_eq!(state.outcome, None);
        resolve_turn(&mut state, [Action::Strike, Action::Strike]);
        assert_eq!(state.outcome, Some(Outcome::Won));
        assert!(resolve_turn(&mut state, [Action::Strike, Action::Strike]).is_empty());
    }

    #[test]
    fn the_same_seed_and_actions_give_the_same_battle() {
        let run = |seed| {
            let mut state = BattleState::new(
                vec![mossling(5), of("c", Element::Water, 4)],
                vec![of("b", Element::Fire, 6), mossling(5)],
                seed,
            );
            play(&mut state, |s| choose_action(s, 0))
        };
        assert_eq!(run(42), run(42));
        assert_ne!(run(42), run(43));
    }

    #[test]
    fn the_rules_do_not_favour_a_side() {
        let mut a = BattleState::new(
            vec![mossling(5), of("c", Element::Water, 4)],
            vec![of("b", Element::Fire, 6)],
            9,
        );
        let mut b = a.flipped();
        for _ in 0..5 {
            let actions = [Action::Strike, Action::Burst];
            resolve_turn(&mut a, actions);
            resolve_turn(&mut b, [actions[1], actions[0]]);
            if a.active(0).speed == a.active(1).speed {
                return; // a tie is settled by the dice, which are not mirrored
            }
            assert_eq!(a.flipped().sides, b.sides);
            assert_eq!(a.flipped().outcome, b.outcome);
        }
    }

    #[test]
    fn a_creature_ten_levels_below_its_foe_cannot_win() {
        let tactics: [fn(&BattleState) -> Action; 4] = [
            |_| Action::Strike,
            |_| Action::Brace,
            |s| choose_action(s, 0),
            |s| {
                if allowed(s, 0, Action::Heart) {
                    Action::Heart
                } else if s.turn % 2 == 0 {
                    Action::Brace
                } else {
                    Action::Strike
                }
            },
        ];
        for seed in 0..20 {
            for tactic in tactics {
                let mut state = BattleState::new(vec![mossling(1)], vec![mossling(11)], seed);
                play(&mut state, tactic);
                assert_ne!(state.outcome, Some(Outcome::Won), "seed {seed}");
            }
        }
    }

    #[test]
    fn an_even_fight_takes_a_few_turns() {
        let mut state = BattleState::new(vec![mossling(10)], vec![mossling(10)], 5);
        play(&mut state, |_| Action::Strike);
        assert!((3..=12).contains(&state.turn), "{}", state.turn);
    }

    #[test]
    fn a_long_battle_ends_in_a_draw() {
        let tank = || Fighter::new("t", Element::Fire, 1, stats(5000, 1, 500, 1), false);
        let mut state = BattleState::new(vec![tank()], vec![tank()], 1);
        play(&mut state, |_| Action::Strike);
        assert_eq!(state.turn, TURN_LIMIT);
        assert_eq!(state.outcome, Some(Outcome::Draw));
    }

    #[test]
    fn a_simulated_battle_is_a_pure_function_of_teams_and_seed() {
        let teams = || {
            (
                vec![mossling(8), of("c", Element::Water, 4)],
                vec![of("b", Element::Fire, 6)],
            )
        };
        let (a, b) = teams();
        let (c, d) = teams();
        assert_eq!(simulate(a, b, 11), simulate(c, d, 11));
        assert!(simulate(teams().0, teams().1, 11).0.outcome.is_some());
    }

    #[test]
    fn a_boss_has_more_health() {
        let s = stats(10, 1, 1, 1);
        assert_eq!(Fighter::new("x", Element::Fire, 1, s, false).max_health, 20);
        assert_eq!(Fighter::new("x", Element::Fire, 1, s, true).max_health, 50);
    }
}
