//! Pure-Rust catalog, watchlist, and WoW challenge logic for the @seckoohtv landing page.

pub const CHANNEL_NAME: &str = "Charlyne | TWITCH STREAMER";
pub const HANDLE: &str = "@seckoohtv";
pub const TAGLINE: &str = "Hi I am Charlyne! Welcome here";
pub const BUSINESS_EMAIL: &str = "Charlyne@loadscreen.gg";
pub const CHANNEL_ID: &str = "UC-svfbygIKeFJzL7emVLgJA";
pub const CHANNEL_URL: &str = "https://youtube.com/@seckoohtv";
pub const TWITCH_URL: &str = "https://www.twitch.tv/charlyne";
pub const INSTAGRAM_URL: &str = "https://www.instagram.com/justcharlyne_/";
pub const DISCORD_URL: &str = "https://www.discord.gg/xBQ8UNUP3y";
pub const PATREON_URL: &str = "https://www.patreon.com/cw/Seckooh";

pub const CATEGORIES: &[&str] = &[
    "All",
    "NA PvP Horde",
    "WoW Forever Shorts",
    "EUW PvP Alliance",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEntry {
    pub id: u32,
    pub video_id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub published: &'static str,
    pub duration_mins: u32,
    pub summary: &'static str,
}

pub const VIDEOS: &[VideoEntry] = &[
    VideoEntry {
        id: 1,
        video_id: "boTP02PzJ74",
        title: "♾️ [NA PVP HORDE] - TAUREN DROOD ALT LEVELING MOOMOO ZE MILK HARVESTER !S",
        category: "NA PvP Horde",
        published: "2026-12-21",
        duration_mins: 160,
        summary: "NA PvP Horde Tauren Druid alt leveling stream with Moomoo ze Milk Harvester.",
    },
    VideoEntry {
        id: 2,
        video_id: "dXao18B1ofs",
        title: "♾️ [NA PVP HORDE] - MOOMOO THE DROOD !s",
        category: "NA PvP Horde",
        published: "2026-12-19",
        duration_mins: 145,
        summary: "Horde PvP leveling and dungeon runs on Moomoo the Drood.",
    },
    VideoEntry {
        id: 3,
        video_id: "sibMOBULEYQ",
        title: "♾️ [NA PVP HORDE] - MOOMOO IS RISING FROM ASHES AGAIN !s",
        category: "NA PvP Horde",
        published: "2026-12-17",
        duration_mins: 150,
        summary: "Moomoo rises from the ashes on NA PvP Horde.",
    },
    VideoEntry {
        id: 4,
        video_id: "KSZogKDeUDY",
        title: "INNOCENT HUNTER TAUREN GETS ACCUSED OF PULLING MOB #worldofwarcraft",
        category: "WoW Forever Shorts",
        published: "2026-12-13",
        duration_mins: 1,
        summary: "81k+ view highlight: innocent Tauren hunter accused of pulling the mob.",
    },
    VideoEntry {
        id: 5,
        video_id: "h-xbxWWG53w",
        title: "FIRST WOW FOREVER RAID... #wowforever",
        category: "WoW Forever Shorts",
        published: "2026-12-15",
        duration_mins: 1,
        summary: "65k+ view highlight from Charlyne's first WoW Forever raid.",
    },
    VideoEntry {
        id: 6,
        video_id: "XgOF07piD4o",
        title: "THE IRS FOUND ME IN WOW FOREVER... #wowforever",
        category: "WoW Forever Shorts",
        published: "2026-12-14",
        duration_mins: 1,
        summary: "61k+ view WoW Forever comedy clip with the in-game tax collector.",
    },
    VideoEntry {
        id: 7,
        video_id: "5jyhtYJkVYo",
        title: "I'M NOT A GNOME , I'M A HUMAN !!! #worldofwarcraftforever",
        category: "WoW Forever Shorts",
        published: "2026-12-16",
        duration_mins: 1,
        summary: "46k+ view clip defending human pride in World of Warcraft.",
    },
    VideoEntry {
        id: 8,
        video_id: "nVPvppOjGnw",
        title: "♾️ [EUW PVP ALLIANCE] - Can you help me chose what to play :D? !s",
        category: "EUW PvP Alliance",
        published: "2026-12-14",
        duration_mins: 135,
        summary: "EUW PvP Alliance stream picking the next class together with chat.",
    },
];

pub const CHALLENGES: &[&str] = &[
    "Roll a Tauren Druid on NA PvP Horde and survive 3 world PvP ambushes without fleeing",
    "Enter a WoW Forever raid without accidentally pulling extra mobs (chat is watching!)",
    "Pay the in-game tax collector in gold before the IRS finds your alt",
    "Defend your Human character's honor when chat calls you a Gnome",
    "Let Twitch chat pick your EUW PvP Alliance alt's class and spec for the night",
    "Clear a dungeon with zero wipes while answering every business & lore yap in chat",
    "Farm 100 milk stacks on Moomoo ze Milk Harvester before logging off",
    "Queue up a 2-hour Horde VOD and drop a clip in Discord for the community",
];

/// Filters videos by category ("All" or empty returns all) and case-insensitive substring query.
pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoEntry> {
    let q = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || v.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            v.title.to_ascii_lowercase().contains(&q)
                || v.category.to_ascii_lowercase().contains(&q)
                || v.summary.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching videos.
pub fn videos_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_videos(category, query)
        .iter()
        .map(|v| {
            format!(
                "{{\"id\":{},\"video_id\":\"{}\",\"title\":\"{}\",\"category\":\"{}\",\
                 \"published\":\"{}\",\"duration_mins\":{},\"summary\":\"{}\"}}",
                v.id,
                esc(v.video_id),
                esc(v.title),
                esc(v.category),
                esc(v.published),
                v.duration_mins,
                esc(v.summary)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Deduplicates valid video IDs from a comma-separated string and sums their durations.
pub fn watchlist_summary(ids_csv: &str) -> (usize, u32) {
    let mut seen: Vec<u32> = Vec::new();
    let mut total_mins: u32 = 0;

    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if !seen.contains(&id) {
                if let Some(video) = VIDEOS.iter().find(|v| v.id == id) {
                    seen.push(id);
                    total_mins += video.duration_mins;
                }
            }
        }
    }
    (seen.len(), total_mins)
}

/// Returns `{"count":N,"total_mins":M}` for the given comma-separated watchlist IDs.
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    let (count, total_mins) = watchlist_summary(ids_csv);
    format!("{{\"count\":{count},\"total_mins\":{total_mins}}}")
}

/// Deterministically selects an alt/raid challenge for the given seed.
pub fn alt_challenge(seed: u32) -> &'static str {
    CHALLENGES[(seed as usize) % CHALLENGES.len()]
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns channel and social metadata as JSON.
pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"tagline\":\"{}\",\"business\":\"{}\",\
         \"channel_id\":\"{}\",\"youtube\":\"{}\",\"twitch\":\"{}\",\"instagram\":\"{}\",\
         \"discord\":\"{}\",\"patreon\":\"{}\"}}",
        esc(CHANNEL_NAME),
        esc(HANDLE),
        esc(TAGLINE),
        esc(BUSINESS_EMAIL),
        esc(CHANNEL_ID),
        esc(CHANNEL_URL),
        esc(TWITCH_URL),
        esc(INSTAGRAM_URL),
        esc(DISCORD_URL),
        esc(PATREON_URL)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_returned_for_all_or_empty() {
        assert_eq!(filter_videos("All", "").len(), VIDEOS.len());
        assert_eq!(filter_videos("", "").len(), VIDEOS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_videos("na pvp horde", "").len(), 3);
        assert_eq!(filter_videos("WOW FOREVER SHORTS", "").len(), 4);
        assert_eq!(filter_videos("EUW PvP Alliance", "").len(), 1);
        assert_eq!(filter_videos("All", "moomoo").len(), 3);
        assert_eq!(filter_videos("WoW Forever Shorts", "tauren").len(), 1);
        assert!(filter_videos("EUW PvP Alliance", "moomoo").is_empty());
    }

    #[test]
    fn video_ids_are_unique() {
        for v in VIDEOS {
            assert_eq!(VIDEOS.iter().filter(|x| x.id == v.id).count(), 1);
            assert_eq!(
                VIDEOS.iter().filter(|x| x.video_id == v.video_id).count(),
                1
            );
        }
    }

    #[test]
    fn watchlist_deduplicates_and_sums_minutes() {
        assert_eq!(watchlist_summary("1, 4, 1, 999, bad"), (2, 161));
        assert_eq!(watchlist_summary(""), (0, 0));
        assert_eq!(
            watchlist_summary_json("2,4"),
            "{\"count\":2,\"total_mins\":146}"
        );
    }

    #[test]
    fn videos_json_is_valid_shape_and_escaped() {
        let j = videos_json("WoW Forever Shorts", "raid");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"video_id\":\"h-xbxWWG53w\""));
        assert_eq!(videos_json("Unknown", ""), "[]");
    }

    #[test]
    fn alt_challenge_wraps_deterministically() {
        assert_eq!(alt_challenge(0), CHALLENGES[0]);
        assert_eq!(alt_challenge(CHALLENGES.len() as u32), CHALLENGES[0]);
        assert_eq!(alt_challenge(3), CHALLENGES[3]);
    }

    #[test]
    fn channel_metadata_urls_are_verified() {
        let meta = channel_meta_json();
        assert!(meta.contains("@seckoohtv"));
        assert!(meta.contains("UC-svfbygIKeFJzL7emVLgJA"));
        assert!(CHANNEL_URL.starts_with("https://youtube.com/@seckoohtv"));
        assert!(TWITCH_URL.contains("twitch.tv/charlyne"));
        assert!(PATREON_URL.contains("patreon.com/cw/Seckooh"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("NA PvP Horde"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
