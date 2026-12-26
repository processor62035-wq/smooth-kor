//! English is the source language; the key is the English text itself.
use crate::config::Lang;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static LANGUAGE: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn set_language(lang: Lang) {
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
}
pub fn polish() -> bool {
    LANGUAGE.load(Ordering::Relaxed) == Lang::Pl as u8
}
pub fn korean() -> bool {
    LANGUAGE.load(Ordering::Relaxed) == Lang::Ko as u8
}

type Table = HashMap<&'static str, &'static str>;
fn table(ko: bool) -> &'static Table {
    static PL: OnceLock<Table> = OnceLock::new();
    static KO: OnceLock<Table> = OnceLock::new();
    let (cache, source) = if ko { (&KO, include_str!("ko.txt")) } else { (&PL, include_str!("pl.txt")) };
    cache.get_or_init(|| source.lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    let ko = korean();
    if ko || polish() {
        table(ko).get(en).copied().unwrap_or(en)
    } else {
        en
    }
}
pub fn known(en: &str) -> bool {
    table(false).contains_key(en) && table(true).contains_key(en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    if korean() {
        return match one {
            "window" => format!("창 {n}개"),
            "agent waits for you" => format!("에이전트 {n}개 응답 대기 중"),
            "agent at work" => format!("에이전트 {n}개 작업 중"),
            "item" => format!("항목 {n}개"),
            "character" => format!("{n}자"),
            "day" => format!("{n}일"),
            "account with limits" => format!("한도가 있는 계정 {n}개"),
            "reset left to use" => format!("초기화 {n}회 남음"),
            _ => format!("{n} {}", if n == 1 { one } else { many }),
        };
    }
    let word = if polish() {
        match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        }
    } else if n == 1 {
        one
    } else {
        many
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

pub fn weekday(w: usize) -> &'static str {
    if korean() {
        ["월요일", "화요일", "수요일", "목요일", "금요일", "토요일", "일요일"][w % 7]
    } else if polish() {
        DAYS_PL[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if korean() {
        ["월", "화", "수", "목", "금", "토", "일"][w % 7]
    } else if polish() {
        SHORT_PL[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    if korean() {
        ["1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월", "12월"][i]
    } else if polish() {
        MONTHS_PL_NOM[i]
    } else {
        MONTHS[i]
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if korean() {
        format!("{} {}일 {}", month(d.m), d.d, weekday(d.weekday()))
    } else if polish() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i])
    } else {
        format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn korean_translations() {
        for key in table(false).keys() {
            let translated = table(true)[key];
            assert!(!translated.is_empty());
            assert_eq!(key.matches("{}").count(), translated.matches("{}").count(), "{key}");
        }
    }
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_language(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_language(Lang::Ko);
        assert_eq!(tr("Settings"), "설정");
        assert_eq!(tr("Unknown key"), "Unknown key");
        assert_eq!(plural(2, "window", "windows", p), "창 2개");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12월 24일 목요일");
        set_language(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
