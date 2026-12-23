//! POS-S028 員工打卡的狀態機與工時計算；不碰資料庫，方便以單元測試窮舉轉換。

use laravel::time::Timestamp;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClockKind {
    ClockIn,
    BreakStart,
    BreakEnd,
    ClockOut,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClockState {
    Off,
    Working,
    OnBreak,
}

impl ClockKind {
    pub const ALL: [ClockKind; 4] = [Self::ClockIn, Self::BreakStart, Self::BreakEnd, Self::ClockOut];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ClockIn => "clock_in",
            Self::BreakStart => "break_start",
            Self::BreakEnd => "break_end",
            Self::ClockOut => "clock_out",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }
}

impl ClockState {
    /// 下班狀態只能上班；上班中可休息或下班；休息中只能結束休息（不可直接下班）。
    pub fn next(self, kind: ClockKind) -> Option<ClockState> {
        match (self, kind) {
            (Self::Off, ClockKind::ClockIn) => Some(Self::Working),
            (Self::Working, ClockKind::BreakStart) => Some(Self::OnBreak),
            (Self::OnBreak, ClockKind::BreakEnd) => Some(Self::Working),
            (Self::Working, ClockKind::ClockOut) => Some(Self::Off),
            _ => None,
        }
    }

    pub fn allowed(self) -> Vec<ClockKind> {
        ClockKind::ALL
            .into_iter()
            .filter(|kind| self.next(*kind).is_some())
            .collect()
    }
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ClockError {
    #[error("目前狀態不能執行此打卡。")]
    InvalidTransition,
    #[error("打卡時間不可早於上一筆紀錄。")]
    BeforeLastEvent,
    #[error("資料庫中的打卡種類無法辨識。")]
    UnknownKind,
}

pub struct Event {
    pub kind: ClockKind,
    pub occurred_at: Timestamp,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Summary {
    pub state: ClockState,
    /// 已完成班段（上班到下班）的工時秒數，已扣除休息。
    pub completed_work_seconds: i64,
}

/// 依時間順序重放事件，得到目前狀態與已完成班段工時。
pub fn summarize(events: &[Event]) -> Result<Summary, ClockError> {
    let mut state = ClockState::Off;
    let mut last: Option<Timestamp> = None;
    let mut started: Option<Timestamp> = None;
    let mut break_started: Option<Timestamp> = None;
    let mut break_seconds = 0_i64;
    let mut total = 0_i64;
    for event in events {
        if last.is_some_and(|last| event.occurred_at < last) {
            return Err(ClockError::BeforeLastEvent);
        }
        state = state.next(event.kind).ok_or(ClockError::InvalidTransition)?;
        let at = event.occurred_at;
        match event.kind {
            ClockKind::ClockIn => {
                started = Some(at);
                break_seconds = 0;
            }
            ClockKind::BreakStart => break_started = Some(at),
            ClockKind::BreakEnd => {
                if let Some(begin) = break_started.take() {
                    break_seconds += at.as_second() - begin.as_second();
                }
            }
            ClockKind::ClockOut => {
                if let Some(begin) = started.take() {
                    total += at.as_second() - begin.as_second() - break_seconds;
                }
            }
        }
        last = Some(at);
    }
    Ok(Summary {
        state,
        completed_work_seconds: total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(second: i64) -> Timestamp {
        Timestamp::from_second(second).unwrap()
    }

    fn event(kind: ClockKind, second: i64) -> Event {
        Event {
            kind,
            occurred_at: at(second),
        }
    }

    #[test]
    fn only_documented_transitions_are_allowed() {
        use ClockKind::*;
        use ClockState::*;
        let allowed = [
            (Off, ClockIn, Working),
            (Working, BreakStart, OnBreak),
            (OnBreak, BreakEnd, Working),
            (Working, ClockOut, Off),
        ];
        for state in [Off, Working, OnBreak] {
            for kind in ClockKind::ALL {
                let expected = allowed.iter().find(|(s, k, _)| *s == state && *k == kind).map(|t| t.2);
                assert_eq!(state.next(kind), expected, "{state:?} + {kind:?}");
            }
        }
        assert_eq!(Off.allowed(), [ClockIn]);
        assert_eq!(Working.allowed(), [BreakStart, ClockOut]);
        assert_eq!(OnBreak.allowed(), [BreakEnd]);
    }

    #[test]
    fn kind_round_trips_through_text() {
        for kind in ClockKind::ALL {
            assert_eq!(ClockKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(ClockKind::parse("lunch"), None);
    }

    #[test]
    fn work_seconds_exclude_breaks() {
        let events = [
            event(ClockKind::ClockIn, 0),
            event(ClockKind::BreakStart, 3_600),
            event(ClockKind::BreakEnd, 5_400),
            event(ClockKind::ClockOut, 10_000),
        ];
        let summary = summarize(&events).unwrap();
        assert_eq!(summary.state, ClockState::Off);
        assert_eq!(summary.completed_work_seconds, 8_200);
    }

    #[test]
    fn open_session_is_not_counted_and_second_session_adds_up() {
        let events = [
            event(ClockKind::ClockIn, 0),
            event(ClockKind::ClockOut, 100),
            event(ClockKind::ClockIn, 200),
            event(ClockKind::BreakStart, 250),
        ];
        let summary = summarize(&events).unwrap();
        assert_eq!(summary.state, ClockState::OnBreak);
        assert_eq!(summary.completed_work_seconds, 100);
    }

    #[test]
    fn replay_rejects_disorder_and_invalid_transitions() {
        assert_eq!(
            summarize(&[event(ClockKind::ClockOut, 0)]),
            Err(ClockError::InvalidTransition)
        );
        assert_eq!(
            summarize(&[event(ClockKind::ClockIn, 10), event(ClockKind::ClockOut, 9)]),
            Err(ClockError::BeforeLastEvent)
        );
    }
}
