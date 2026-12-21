const FALLBACK_VIDEOS = [
  { id: 1, video_id: "boTP02PzJ74", title: "♾️ [NA PVP HORDE] - TAUREN DROOD ALT LEVELING MOOMOO ZE MILK HARVESTER !S", category: "NA PvP Horde", published: "2026-12-21", duration_mins: 160, summary: "NA PvP Horde Tauren Druid alt leveling stream with Moomoo ze Milk Harvester." },
  { id: 2, video_id: "dXao18B1ofs", title: "♾️ [NA PVP HORDE] - MOOMOO THE DROOD !s", category: "NA PvP Horde", published: "2026-12-19", duration_mins: 145, summary: "Horde PvP leveling and dungeon runs on Moomoo the Drood." },
  { id: 3, video_id: "sibMOBULEYQ", title: "♾️ [NA PVP HORDE] - MOOMOO IS RISING FROM ASHES AGAIN !s", category: "NA PvP Horde", published: "2026-12-17", duration_mins: 150, summary: "Moomoo rises from the ashes on NA PvP Horde." },
  { id: 4, video_id: "KSZogKDeUDY", title: "INNOCENT HUNTER TAUREN GETS ACCUSED OF PULLING MOB #worldofwarcraft", category: "WoW Forever Shorts", published: "2026-12-13", duration_mins: 1, summary: "81k+ view highlight: innocent Tauren hunter accused of pulling the mob." },
  { id: 5, video_id: "h-xbxWWG53w", title: "FIRST WOW FOREVER RAID... #wowforever", category: "WoW Forever Shorts", published: "2026-12-15", duration_mins: 1, summary: "65k+ view highlight from Charlyne's first WoW Forever raid." },
  { id: 6, video_id: "XgOF07piD4o", title: "THE IRS FOUND ME IN WOW FOREVER... #wowforever", category: "WoW Forever Shorts", published: "2026-12-14", duration_mins: 1, summary: "61k+ view WoW Forever comedy clip with the in-game tax collector." },
  { id: 7, video_id: "5jyhtYJkVYo", title: "I'M NOT A GNOME , I'M A HUMAN !!! #worldofwarcraftforever", category: "WoW Forever Shorts", published: "2026-12-16", duration_mins: 1, summary: "46k+ view clip defending human pride in World of Warcraft." },
  { id: 8, video_id: "nVPvppOjGnw", title: "♾️ [EUW PVP ALLIANCE] - Can you help me chose what to play :D? !s", category: "EUW PvP Alliance", published: "2026-12-14", duration_mins: 135, summary: "EUW PvP Alliance stream picking the next class together with chat." },
];

const FALLBACK_CHALLENGES = [
  "Roll a Tauren Druid on NA PvP Horde and survive 3 world PvP ambushes without fleeing",
  "Enter a WoW Forever raid without accidentally pulling extra mobs (chat is watching!)",
  "Pay the in-game tax collector in gold before the IRS finds your alt",
  "Defend your Human character's honor when chat calls you a Gnome",
  "Let Twitch chat pick your EUW PvP Alliance alt's class and spec for the night",
  "Clear a dungeon with zero wipes while answering every business & lore yap in chat",
  "Farm 100 milk stacks on Moomoo ze Milk Harvester before logging off",
  "Queue up a 2-hour Horde VOD and drop a clip in Discord for the community",
];

let wasm = null;
const badge = document.getElementById("wasm-badge");

try {
  wasm = await import("./pkg/seckoohtv_wasm.js");
  await wasm.default();
  if (badge) {
    badge.textContent = "Rust + WASM Active";
    badge.classList.add("active");
  }
} catch (err) {
  console.info("WASM unavailable locally, using JS fallback:", err.message);
  wasm = null;
  if (badge) badge.textContent = "JS Fallback Mode";
}

const getVideos = (category, query) => {
  if (wasm) return JSON.parse(wasm.videos_json(category, query));
  const q = query.trim().toLowerCase();
  return FALLBACK_VIDEOS.filter((v) => {
    const catOk = category === "All" || v.category === category;
    if (!catOk) return false;
    if (!q) return true;
    return (
      v.title.toLowerCase().includes(q) ||
      v.category.toLowerCase().includes(q) ||
      v.summary.toLowerCase().includes(q)
    );
  });
};

const getWatchlistSummary = (ids) => {
  if (wasm) return JSON.parse(wasm.watchlist_summary_json(ids.join(",")));
  const uniq = [...new Set(ids)].filter((id) => FALLBACK_VIDEOS.some((v) => v.id === id));
  const total_mins = uniq.reduce(
    (sum, id) => sum + (FALLBACK_VIDEOS.find((v) => v.id === id)?.duration_mins || 0),
    0
  );
  return { count: uniq.length, total_mins };
};

const getChallenge = (seed) =>
  wasm ? wasm.alt_challenge(seed) : FALLBACK_CHALLENGES[seed % FALLBACK_CHALLENGES.length];

const STORAGE_KEY = "seckoohtv_watchlist_v1";
const CATEGORIES = ["All", "NA PvP Horde", "WoW Forever Shorts", "EUW PvP Alliance"];

let currentCategory = "All";
let currentQuery = "";
let challengeSeed = Math.floor(Date.now() / 86400000);
let watchlist = [];

try {
  const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || "[]");
  if (Array.isArray(saved)) watchlist = saved.filter((n) => Number.isInteger(n));
} catch {
  watchlist = [];
}

const tabsEl = document.getElementById("tabs");
const gridEl = document.getElementById("video-grid");
const searchEl = document.getElementById("search");
const countEl = document.getElementById("watchlist-count");
const minsEl = document.getElementById("watchlist-mins");
const clearBtn = document.getElementById("clear-watchlist");
const challengeEl = document.getElementById("challenge-text");
const rollBtn = document.getElementById("roll-challenge");

function saveWatchlist() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(watchlist));
  } catch {
    // ignore storage errors
  }
}

function updateWatchlistBar() {
  const { count, total_mins } = getWatchlistSummary(watchlist);
  if (countEl) countEl.textContent = String(count);
  if (minsEl) minsEl.textContent = String(total_mins);
}

function renderTabs() {
  if (!tabsEl) return;
  tabsEl.replaceChildren(
    ...CATEGORIES.map((cat) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = cat;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", String(cat === currentCategory));
      btn.onclick = () => {
        currentCategory = cat;
        renderTabs();
        renderVideos();
      };
      return btn;
    })
  );
}

function renderVideos() {
  if (!gridEl) return;
  const videos = getVideos(currentCategory, currentQuery);
  if (videos.length === 0) {
    const empty = document.createElement("p");
    empty.className = "section-sub";
    empty.textContent = "No matching streams or Shorts found. Try clearing your search!";
    gridEl.replaceChildren(empty);
    return;
  }

  gridEl.replaceChildren(
    ...videos.map((v) => {
      const card = document.createElement("article");
      card.className = "video-card";

      const thumbWrap = document.createElement("a");
      thumbWrap.className = "thumb-wrap";
      thumbWrap.href = `https://www.youtube.com/watch?v=${v.video_id}`;
      thumbWrap.target = "_blank";
      thumbWrap.rel = "noopener noreferrer";

      const img = document.createElement("img");
      img.src = `https://i.ytimg.com/vi/${v.video_id}/hqdefault.jpg`;
      img.alt = v.title;
      img.loading = "lazy";

      const dur = document.createElement("span");
      dur.className = "duration-tag";
      dur.textContent = v.duration_mins === 1 ? "Short" : `${v.duration_mins}m VOD`;
      thumbWrap.append(img, dur);

      const body = document.createElement("div");
      body.className = "video-body";

      const cat = document.createElement("span");
      cat.className = "video-cat";
      cat.textContent = `${v.category} · ${v.published}`;

      const title = document.createElement("h3");
      title.className = "video-title";
      title.textContent = v.title;

      const summary = document.createElement("p");
      summary.className = "video-summary";
      summary.textContent = v.summary;

      const actions = document.createElement("div");
      actions.className = "video-actions";

      const link = document.createElement("a");
      link.className = "watch-link";
      link.href = `https://www.youtube.com/watch?v=${v.video_id}`;
      link.target = "_blank";
      link.rel = "noopener noreferrer";
      link.textContent = "Watch on YouTube →";

      const pickBtn = document.createElement("button");
      pickBtn.type = "button";
      const inList = watchlist.includes(v.id);
      pickBtn.className = `pick-btn${inList ? " picked" : ""}`;
      pickBtn.textContent = inList ? "In Queue ✓" : "+ Queue";
      pickBtn.onclick = () => {
        if (watchlist.includes(v.id)) {
          watchlist = watchlist.filter((id) => id !== v.id);
        } else {
          watchlist = [...watchlist, v.id];
        }
        saveWatchlist();
        updateWatchlistBar();
        renderVideos();
      };

      actions.append(link, pickBtn);
      body.append(cat, title, summary, actions);
      card.append(thumbWrap, body);
      return card;
    })
  );
}

if (searchEl) {
  searchEl.addEventListener("input", (e) => {
    currentQuery = e.target.value;
    renderVideos();
  });
}

if (clearBtn) {
  clearBtn.onclick = () => {
    watchlist = [];
    saveWatchlist();
    updateWatchlistBar();
    renderVideos();
  };
}

if (rollBtn && challengeEl) {
  challengeEl.textContent = getChallenge(challengeSeed);
  rollBtn.onclick = () => {
    challengeSeed += 1;
    challengeEl.textContent = getChallenge(challengeSeed);
  };
}

renderTabs();
renderVideos();
updateWatchlistBar();
