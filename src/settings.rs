use crate::clock::timestamp_key;
use std::collections::BTreeSet;

const VERSION: &str = "v2";
const EYE_ICON: &str = "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' \
    fill='none' stroke='%23e9edef' stroke-opacity='.45' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'%3E\
    %3Cpath d='M3 10c2.5 3 5.5 4.5 9 4.5s6.5-1.5 9-4.5M5 12.5 3.5 15M9 14.2 8.3 17M15 14.2l.7 2.8M19 12.5l1.5 2.5'/%3E\
    %3C/svg%3E\")";
const EYE_BUTTON: &str = ".zaplur-eye{display:none;position:absolute;z-index:2;padding:0;border:1px solid #ffffff26;\
    border-radius:999px;cursor:pointer;pointer-events:auto!important}";
const SKELETON: &str = "background:#8696a02e";
const PINNED: &str = "[data-testid=conversation-subheader]";
const SENDER_AVATAR: &str = "#main [data-testid=group-chat-profile-picture]";
const HEADER_AVATAR: &str = "[data-testid=conversation-header-avatar]";
const HEADER_TEXT: [&str; 2] =
    ["[data-testid=conversation-info-header-chat-title-name]", "[data-testid=chat-subtitle]"];
const HEADER_IMAGES: &str = "#main header img,#main header image";
const ROW: &str = "#main [data-testid^=\"conv-msg-\"]";
const NEW_MARK: &str = ":not([data-zaplur=new])";
const BUBBLE: &str = "[data-testid=msg-container]";
const COVERED_TEXT: [&str; 2] = ["[data-testid=cell-frame-title]", "[data-testid=cell-frame-secondary]"];
const AVATAR_COLUMN: &str = "[data-testid=cell-frame-container]>div:first-child";
const OWN_AVATAR: &str = "[data-testid=message-yourself-row] div:has(>img)";
const COMMUNITY_LABEL: &str = "[data-testid=cell-frame-label]>span[title]";

pub struct Settings {
    enabled: bool,
    hide_list: bool,
    since: u64,
    hidden_chats: BTreeSet<String>,
}

fn normalize(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn cover(selector: &str, inset: &str, radius: &str, paint: &str) -> String {
    format!(
        "{selector}{{position:relative;pointer-events:none!important}}\
         {selector}>*{{opacity:0!important}}\
         {selector}::after{{content:\"\"!important;position:absolute!important;inset:{inset}!important;\
         width:auto!important;height:auto!important;opacity:1!important;z-index:1;border-radius:{radius};{paint}}}"
    )
}

fn disc(selector: &str, left: &str) -> String {
    let base = cover(selector, "auto", "50%", SKELETON);
    format!("{base}{selector}::after{{left:{left}!important;top:calc(50% - 24px)!important;width:48px!important;height:48px!important;border:0!important}}")
}

fn redact_rows(row: &str) -> String {
    let bubble = format!("{row} {BUBBLE}");
    let covered = format!("{bubble}:not([data-zaplur-shown])");
    let base = cover(&covered, "0", "8px", SKELETON);
    format!(
        "{bubble}{{position:relative}}{base}{row}:not(:has({BUBBLE}))>*{{opacity:0!important}}\
         {covered}>.zaplur-eye{{display:block!important;opacity:1!important;left:50%;top:50%;\
         transform:translate(-50%,-50%);width:44px;height:24px;background:#0b141acc {EYE_ICON} center/18px no-repeat}}\
         {bubble}[data-zaplur-shown]>.zaplur-eye{{display:block!important;right:-30px;top:4px;width:24px;height:24px;\
         background:#0b141acc {EYE_ICON} center/16px no-repeat}}"
    )
}

impl Settings {
    pub fn new(now: u64) -> Self {
        Settings { enabled: true, hide_list: true, since: now, hidden_chats: BTreeSet::new() }
    }

    pub fn parse(saved: &str, now: u64) -> Self {
        let mut lines = saved.lines();
        if lines.next() != Some(VERSION) {
            return Settings::new(now);
        }
        let enabled = lines.next() != Some("off");
        let hide_list = lines.next() != Some("off");
        let since = lines.next().and_then(|line| line.parse().ok()).unwrap_or(now);
        let hidden_chats = lines.map(normalize).filter(|name| !name.is_empty()).collect();
        Settings { enabled, hide_list, since, hidden_chats }
    }

    pub fn serialize(&self) -> String {
        let since = self.since.to_string();
        [VERSION, on_off(self.enabled), on_off(self.hide_list), &since]
            .into_iter()
            .chain(self.hidden_chats.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn hides_list(&self) -> bool {
        self.hide_list
    }

    pub fn hides_chat(&self, name: &str) -> bool {
        self.hidden_chats.contains(&normalize(name))
    }

    pub fn toggle_enabled(&mut self, now: u64) -> bool {
        self.enabled = !self.enabled;
        if self.enabled {
            self.since = now;
        }
        self.enabled
    }

    pub fn toggle_list(&mut self) -> bool {
        self.hide_list = !self.hide_list;
        self.hide_list
    }

    pub fn toggle_chat(&mut self, name: &str) -> bool {
        let name = normalize(name);
        if name.is_empty() || self.hidden_chats.remove(&name) {
            return false;
        }
        self.hidden_chats.insert(name)
    }

    pub fn first_new(&self, prefixes: &str, month_first: bool) -> Option<usize> {
        prefixes
            .split('\n')
            .position(|prefix| timestamp_key(prefix, month_first).is_some_and(|sent| sent > self.since))
    }

    pub fn stylesheet(&self, open_chat: &str) -> String {
        if !self.enabled {
            return String::new();
        }
        let mut css = String::new();
        if self.hide_list {
            COVERED_TEXT
                .iter()
                .for_each(|target| css.push_str(&cover(target, "5px 18% 5px 0", "999px", SKELETON)));
            css.push_str(&disc(AVATAR_COLUMN, "13px"));
            css.push_str(&disc(OWN_AVATAR, "0"));
            HEADER_TEXT
                .iter()
                .for_each(|target| css.push_str(&cover(target, "4px 65% 4px 0", "999px", SKELETON)));
            css.push_str(&cover(HEADER_AVATAR, "0", "50%", SKELETON));
            css.push_str(&format!("{HEADER_IMAGES}{{opacity:0!important}}"));
            css.push_str(&format!("{COMMUNITY_LABEL}{{opacity:0!important}}"));
        }
        css.push_str(&cover(PINNED, "12px 16px", "999px", SKELETON));
        css.push_str(&format!(
            "{SENDER_AVATAR}{{{SKELETON}!important;border-radius:50%}}{SENDER_AVATAR}>*{{opacity:0!important}}"
        ));
        let whole_chat = self.hides_chat(open_chat);
        let filter = if whole_chat { "" } else { NEW_MARK };
        css.push_str(EYE_BUTTON);
        css.push_str(&redact_rows(&format!("{ROW}{filter}")));
        css
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 202612232200;

    #[test]
    fn never_uses_reversible_effects() {
        let css = Settings::new(NOW).stylesheet("x");
        assert!(!css.contains("blur") && !css.contains(":hover"));
    }

    #[test]
    fn draws_one_avatar_disc_of_the_same_size_everywhere() {
        let css = Settings::new(NOW).stylesheet("x");
        assert_eq!(css.matches("width:48px!important;height:48px").count(), 2);
    }

    #[test]
    fn covers_pinned_messages_senders_and_header() {
        let css = Settings::new(NOW).stylesheet("x");
        for target in [PINNED, SENDER_AVATAR, HEADER_AVATAR, HEADER_TEXT[0], HEADER_TEXT[1]] {
            assert!(css.contains(target), "{target}");
        }
    }

    #[test]
    fn offers_a_button_to_reveal_one_message() {
        let css = Settings::new(NOW).stylesheet("x");
        assert!(css.contains(":not([data-zaplur-shown])") && css.contains(".zaplur-eye"));
    }

    #[test]
    fn keeps_the_original_layout() {
        let css = Settings::new(NOW).stylesheet("x");
        assert!(!css.contains("height:3") && !css.contains("overflow"));
    }

    #[test]
    fn hides_only_old_messages_in_unmarked_chats() {
        let mut settings = Settings::new(NOW);
        assert!(settings.stylesheet("x").contains(NEW_MARK));
        settings.toggle_chat("Canal X");
        assert!(!settings.stylesheet("canal  x").contains(NEW_MARK));
    }

    #[test]
    fn finds_the_first_message_after_activation() {
        let prefixes = "[21:00, 23/12/2026] a: \n\n[22:00, 23/12/2026] a: \n[22:01, 23/12/2026] a: ";
        assert_eq!(Settings::new(NOW).first_new(prefixes, false), Some(3));
        assert_eq!(Settings::new(NOW).first_new("\n", false), None);
    }

    #[test]
    fn can_be_turned_off_and_restarts_the_clock() {
        let mut settings = Settings::new(NOW);
        assert!(!settings.toggle_enabled(NOW));
        assert!(settings.stylesheet("x").is_empty());
        assert!(settings.toggle_enabled(NOW + 5));
        assert_eq!(Settings::parse(&settings.serialize(), 0).since, NOW + 5);
    }
}
