//! The Loot Gobbler server as the app sees it (Java `GobblerServer`'s state, without its HTTP: the app's network
//! thread makes the calls, see lg-net): the address, the session, whether it is online, who is logged in.

use lg_world::json::Json;

/// The API version this client speaks.
pub const API_VERSION: i64 = 1;

/// A failed call (Java `ServerException`, or the connection's own failure).
#[derive(Debug, Clone)]
pub enum Error {
    /// The server's answer: its HTTP status, its stable code, the message to show; on a revision conflict the
    /// document it has.
    Server { status: u16, code: String, message: String, current: Option<DataItem> },
    /// No answer (Java `message` for the exception).
    Net(String),
}

impl Error {
    /// What to show for it (Java `GobblerServer.message`).
    pub fn message(&self) -> String {
        match self {
            Error::Server { message, .. } => message.clone(),
            Error::Net(m) => m.clone(),
        }
    }

    pub fn code(&self) -> &str {
        match self {
            Error::Server { code, .. } => code,
            Error::Net(_) => "",
        }
    }

    pub fn status(&self) -> u16 {
        match self {
            Error::Server { status, .. } => *status,
            Error::Net(_) => 0,
        }
    }
}

/// What the server reports of itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub version: String,
    pub api_version: i64,
    pub admin_claimed: bool,
    pub registration: String,
}

/// An account.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    pub ign: String,
    pub status: String,
    pub role: String,
    pub root: bool,
    pub created_at: i64,
    pub last_login_at: Option<i64>,
    /// In the admins' user list: when their Gobbler last used the server (their session's last use, kept to the
    /// hour); None: no session left.
    pub last_seen_at: Option<i64>,
    /// In the admins' user list: the app of the session used last, e.g. "Rust v0.0.1" ("" if not known).
    pub client: String,
    /// In the admins' user list: their guild as their profile has it ("": in none); None: no profile synced yet.
    pub guild: Option<String>,
}

impl User {
    pub fn rank(&self) -> i32 {
        if self.root {
            3
        } else {
            match self.role.as_str() {
                "admin" => 2,
                "moderator" => 1,
                _ => 0,
            }
        }
    }

    pub fn at_least_moderator(&self) -> bool {
        self.rank() >= 1
    }

    pub fn at_least_admin(&self) -> bool {
        self.rank() >= 2
    }

    pub fn role_name(&self) -> &'static str {
        if self.root {
            return "Root admin";
        }
        match self.role.as_str() {
            "admin" => "Admin",
            "moderator" => "Moderator",
            _ => "Member",
        }
    }
}

/// One of the player's documents on the server.
#[derive(Debug, Clone, PartialEq)]
pub struct DataItem {
    pub revision: i64,
    pub updated_at: i64,
    pub data: Option<Json>,
}

// --- reading the server's answers (Gson into the Java classes: missing or null fields keep their defaults) ---

pub fn long(v: Option<&Json>) -> i64 {
    match v {
        Some(Json::Number(n)) | Some(Json::String(n)) => n.parse::<f64>().map_or(0, |f| f as i64),
        _ => 0,
    }
}

pub fn text(v: Option<&Json>) -> String {
    match v {
        Some(Json::String(s)) => s.clone(),
        _ => String::new(),
    }
}

pub fn boolean(v: Option<&Json>) -> bool {
    matches!(v, Some(Json::Bool(true)))
}

pub fn user_of(j: &Json) -> User {
    User {
        id: long(j.get("id")),
        ign: text(j.get("ign")),
        status: text(j.get("status")),
        role: j.get("role").map_or("user".into(), |_| text(j.get("role"))),
        root: boolean(j.get("root")),
        created_at: long(j.get("createdAt")),
        last_login_at: j.get("lastLoginAt").filter(|v| !matches!(v, Json::Null)).map(|v| long(Some(v))),
        last_seen_at: Some(long(j.get("lastSeenAt"))).filter(|t| *t > 0),
        client: text(j.get("client")),
        guild: j.get("guild").map(|g| text(Some(g)).trim().to_string()),
    }
}

pub fn item_of(j: &Json) -> DataItem {
    DataItem {
        revision: long(j.get("revision")),
        updated_at: long(j.get("updatedAt")),
        data: j.get("data").filter(|d| !matches!(d, Json::Null)).cloned(),
    }
}

/// Java `normalize`: "loot.example.com/" is https://loot.example.com; a trailing /api/v1 is dropped.
pub fn normalize(address: &str) -> String {
    let mut s = address.trim().to_string();
    if s.is_empty() {
        return s;
    }
    if !s.contains("://") {
        s = format!("https://{s}");
    }
    while s.ends_with('/') {
        s.pop();
    }
    if let Some(t) = s.strip_suffix("/api/v1") {
        s = t.to_string();
    }
    s
}

/// Java `GobblerServer.State`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Disconnected,
    Connecting,
    Online,
    Unreachable,
}

/// The connection test's result (Java `TestResult`).
#[derive(Debug, Clone, Default)]
pub struct TestResult {
    pub status: Status,
    pub millis: i64,
    pub your_ip: String,
    pub private_ip: bool,
    pub user: Option<User>,
    pub session_sent: bool,
}

/// A registration waiting for approval: its server, IGN and one-time key.
#[derive(Debug, Clone, PartialEq)]
pub struct Pending {
    pub url: String,
    pub ign: String,
    pub key: String,
}

/// The saved waiting registration ("<url>\t<IGN>\t<key>").
fn pending_of(v: &str) -> Option<Pending> {
    let mut it = v.trim().split('\t');
    let (url, ign, key) = (it.next()?, it.next()?, it.next()?);
    (!url.is_empty() && !key.is_empty()).then(|| Pending { url: url.into(), ign: ign.into(), key: key.into() })
}

/// A call for the network thread to make.
#[derive(Debug, Clone)]
pub enum Job {
    /// The status, then (with a session) who is logged in.
    Connect {
        url: String,
        token: String,
    },
    /// The status, then a ping.
    Test {
        url: String,
        token: String,
    },
    Login {
        url: String,
        ign: String,
        password: String,
        client: String,
    },
    /// Registers; an account that is active at once is logged in.
    Register {
        url: String,
        ign: String,
        password: String,
        role_token: String,
        client: String,
    },
    Logout {
        url: String,
        token: String,
    },
    /// A registration's pending key: logged in once the account is approved.
    Pending {
        url: String,
        key: String,
        client: String,
    },
    Redeem {
        url: String,
        token: String,
        role_token: String,
    },
    /// Any other call: its answer comes back as `Done::Call` with the tag.
    Call {
        url: String,
        token: String,
        method: String,
        path: String,
        body: Option<String>,
        tag: String,
    },
    /// A new password with a reset code, then logged in with it.
    Reset {
        url: String,
        ign: String,
        code: String,
        password: String,
        client: String,
        forgot: bool,
    },
    /// A new password, proven with the current one.
    Change {
        url: String,
        token: String,
        current: String,
        password: String,
    },
    Data {
        url: String,
        token: String,
    },
    Put {
        url: String,
        token: String,
        kind: String,
        base: i64,
        text: String,
    },
}

/// A call's answer.
#[derive(Debug, Clone)]
pub enum Done {
    Connect {
        url: String,
        status: Result<Status, Error>,
        me: Option<Result<User, Error>>,
    },
    Test {
        url: String,
        result: Result<TestResult, Error>,
    },
    Login {
        url: String,
        result: Result<(String, User), Error>,
    },
    /// The session if the new account was logged in; else the key that logs it in once approved.
    Register {
        url: String,
        result: Result<(Option<String>, User), Error>,
        pending_key: String,
    },
    /// The session once approved; None while still waiting.
    Pending {
        url: String,
        key: String,
        result: Result<Option<(String, User)>, Error>,
    },
    Redeem {
        url: String,
        result: Result<User, Error>,
    },
    Call {
        url: String,
        path: String,
        tag: String,
        result: Result<Option<Json>, Error>,
    },
    /// The new session (after a reset), or none (a change).
    Password {
        url: String,
        forgot: bool,
        result: Result<Option<(String, User)>, Error>,
    },
    Data {
        url: String,
        result: Result<Vec<(String, DataItem)>, Error>,
    },
    Put {
        url: String,
        kind: String,
        result: Result<i64, Error>,
    },
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// Java `GuildPanel.loadError`'s text without the guild name: "no_guild" says the guild is not known (the views
/// that know your guild word it themselves); else the message.
pub fn load_error_text(e: &Error, guild: Option<&str>) -> String {
    if e.code() == "no_guild" {
        match guild.filter(|g| !g.is_empty()) {
            None => "Your guild is not known yet. Enter the game once with Loot Gobbler running; it is uploaded on the next sync.".into(),
            Some(g) => format!("Your guild ({g}) is not on the server yet. It is uploaded on the next sync (Server tab: Sync now)."),
        }
    } else {
        format!("Could not load the guild: {}", e.message())
    }
}

/// Java `newPasswordProblem`: why a new password cannot be used (as the server checks it).
pub fn new_password_problem(password: &str, again: &str) -> Option<String> {
    let n = password.chars().count();
    if !(8..=128).contains(&n) {
        return Some("The new password must be 8 to 128 characters.".into());
    }
    if password != again {
        return Some("The two new passwords are not the same.".into());
    }
    None
}

const KEY_URL: &str = "serverUrl";
/// A registration waiting for approval: "<server url>\t<IGN>\t<pending key>" (never the password).
const KEY_PENDING: &str = "serverPendingKey";
/// How often a waiting registration asks whether it was approved.
const PENDING_EVERY_MS: i64 = 60_000;
/// How often the cheater reports are asked again.
const REPORTS_EVERY_MS: i64 = 300_000;
/// Telling the server the seasons failed: again after this long.
const SEASONS_RETRY_MS: i64 = 300_000;
const KEY_TOKEN: &str = "serverToken";
/// How long after the server could not be reached it is tried again.
const RECONNECT_MS: i64 = 60_000;

/// Java `GobblerServer`: the server this client is connected to and the session on it. Calls go out as `jobs`,
/// answers come back through `done`; the settings to save go out as `props`.
#[derive(Debug, Default)]
pub struct Connection {
    pub url: String,
    pub token: String,
    pub state: State,
    pub status: Option<Status>,
    pub user: Option<User>,
    /// Why the last connect failed.
    pub error: String,
    /// Not reachable: when to try the saved server again (0: not set). A server down when the app started is
    /// found once it is back, its session and the sync taking up from there.
    reconnect_at: i64,
    /// A registration waiting for approval, and when it asks next.
    pub pending: Option<Pending>,
    pending_at: i64,
    /// "Loot Gobbler <version>", sent on logging in.
    pub client: String,
    pub jobs: Vec<Job>,
    pub props: Vec<(String, String)>,
    /// The Server tab's lines under the connection and the account, and the last connection test (None: none;
    /// Some(None): testing).
    pub connection_feedback: String,
    pub account_feedback: String,
    pub test: Option<Option<Result<TestResult, String>>>,
    /// A test waits for the connect to the typed address.
    test_after: bool,
    /// Logged in or registered: the password field empties.
    pub clear_password: bool,
    pub clear_register_token: bool,
    pub clear_redeem: bool,
    /// For moderators and admins: the approval queue, the members, the moderator tokens.
    pub moderation: Moderation,
    /// The item score weights and the guild settings (Java `ItemScore`, `Guildmates.settings`); `loaded` counts
    /// their loads, so the Server tab's fields show them again.
    pub weights: ScoreWeights,
    pub guild_settings: GuildSettings,
    pub loaded: u64,
    /// The Guild tab's leaderboard, drops and member profile.
    pub guild: crate::guild::GuildState,
    /// The game's seasons last told to the server (with the server and account), and when to try again after a
    /// failure.
    seasons_sent: String,
    seasons_next_at: i64,
    /// The server knows no season caravan (from before seasons): the all-time one is asked.
    caravan_all_time: bool,
    /// The players the server's members reported as cheaters (lower-case name); `reports_version` counts their
    /// changes, `report_feedback` is the last report's outcome. Asked every few minutes; the server and account
    /// they came from, so another's are never shown.
    pub reports: std::collections::HashMap<String, crate::reports::Reported>,
    pub reports_version: u64,
    /// The players members' Gobblers saw as potential cheaters (lower-case name), with the reports.
    pub flagged: std::collections::HashMap<String, crate::reports::Flagged>,
    /// The potential cheaters your runs showed, sent up to this run's start (for this server and account).
    sightings_upto: i64,
    sightings_from: String,
    sightings_busy: bool,
    /// The Playbag's who plays with whom over the whole guild (every member's runs, put together by the server); when
    /// it was last asked, for which server and account.
    pub guild_together: Option<Result<crate::playbag::Together, String>>,
    pub together_version: u64,
    together_at: i64,
    together_from: String,
    /// The Playbag's guild dungeons per day (every member's, counted by the server); when last asked, for which
    /// server, account and day count.
    pub guild_daily: Option<Result<crate::playbag::Daily, String>>,
    pub daily_version: u64,
    daily_at: i64,
    daily_from: String,
    pub report_feedback: String,
    reports_from: String,
    reports_at: i64,
    /// Your guildmates (Java `Guildmates`).
    pub mates: crate::guild::Mates,
    /// The Profile's guild card.
    pub profile_guild: crate::guild::ProfileGuild,
    /// The gUPE trades waiting for the partner's report (Java `GuildUpe`).
    pub gupe: crate::guild::GuildUpe,
    /// What the bell lists (Java `Notifications`): newest first, and whether something new came since it was
    /// last opened.
    pub notifications: Vec<Notification>,
    pub unread: bool,
    /// Java `ApprovalWatcher`: the moderator account watched, the players already notified about, when it checks.
    watched: String,
    seen: std::collections::HashSet<i64>,
    check_at: i64,
}

/// One entry of the bell: a key (posted again, it is replaced), a title and a line.
#[derive(Debug, Clone, PartialEq)]
pub struct Notification {
    pub key: String,
    pub title: String,
    pub text: String,
    pub time: i64,
}

/// An unused moderator token.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenToken {
    pub id: i64,
    pub note: String,
    pub created_by: String,
    pub created_at: i64,
    pub expires_at: Option<i64>,
}

/// A moderator token just made: shown once.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IssuedToken {
    pub id: i64,
    pub token: String,
    pub note: String,
    pub expires_at: i64,
}

/// A password reset code made for a player: shown once.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResetCode {
    pub code: String,
    pub ign: String,
    pub expires_at: i64,
}

/// The item score weights (0 to 1 each), set by an admin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScoreWeights {
    pub feed_power: f64,
    pub difficulty: f64,
    pub rarity: f64,
}

impl Default for ScoreWeights {
    fn default() -> Self {
        ScoreWeights { feed_power: 1.0, difficulty: 1.0, rarity: 1.0 }
    }
}

/// What the guild views compute with and shared loot goes to: the hits per minute a run counts as average, and the
/// guild's Discord webhooks (set by admins; every member's shared loot cards go to them too).
#[derive(Debug, Clone, PartialEq)]
pub struct GuildSettings {
    pub baseline_hpm: f64,
    pub discord_webhooks: Vec<crate::discord::Hook>,
}

impl Default for GuildSettings {
    fn default() -> Self {
        GuildSettings { baseline_hpm: 50.0, discord_webhooks: Vec::new() }
    }
}

/// The Server tab's moderation state (Java `ServerPanel`'s lists and feedback lines).
#[derive(Debug, Default)]
pub struct Moderation {
    pub pending: Vec<User>,
    pub members: Vec<User>,
    pub tokens: Vec<OpenToken>,
    pub last_issued: Option<IssuedToken>,
    /// The account and role the lists were loaded for.
    loaded_for: String,
    pub feedback: String,
    pub tokens_feedback: String,
    pub scoring_feedback: String,
    pub guild_feedback: String,
    pub hooks_feedback: String,
    /// A reset code to show (and copy) once.
    pub reset_code: Option<ResetCode>,
    /// A token was made: the note field empties.
    pub clear_note: bool,
}

fn double(v: Option<&Json>, default: f64) -> f64 {
    match v {
        Some(Json::Number(n)) | Some(Json::String(n)) => n.parse().unwrap_or(default),
        _ => default,
    }
}

fn users_of(j: &Json, key: &str) -> Vec<User> {
    match j.get(key) {
        Some(Json::Array(a)) => a.iter().map(user_of).collect(),
        _ => Vec::new(),
    }
}

fn weights_of(j: &Json) -> ScoreWeights {
    ScoreWeights {
        feed_power: double(j.get("feedPower"), 1.0),
        difficulty: double(j.get("difficulty"), 1.0),
        rarity: double(j.get("rarity"), 1.0),
    }
}

/// A number as Gson writes a double.
fn num(d: f64) -> String {
    crate::gson_out::double(d)
}

impl Connection {
    /// The saved server and session (Java reads them on start).
    pub fn new(props: &crate::properties::Properties, client: &str) -> Connection {
        Connection {
            url: props.get(KEY_URL).unwrap_or("").trim().to_string(),
            token: props.get(KEY_TOKEN).unwrap_or("").trim().to_string(),
            pending: props.get(KEY_PENDING).and_then(pending_of),
            client: client.to_string(),
            ..Default::default()
        }
    }

    /// "<url>|<user id>" while logged in and online, else "".
    pub fn account(&self) -> String {
        match (&self.user, self.state) {
            (Some(u), State::Online) => format!("{}|{}", self.url, u.id),
            _ => String::new(),
        }
    }

    pub fn encrypted(&self) -> bool {
        self.url.starts_with("https://")
    }

    fn save(&mut self, key: &str, value: &str) {
        self.props.push((key.to_string(), value.to_string()));
    }

    /// Java `reconnect`: to the saved server, if there is one (on start).
    pub fn reconnect(&mut self) {
        if !self.url.is_empty() {
            let url = self.url.clone();
            self.connect(&url);
        }
    }

    /// Java `connect`: saves the address ("loot.example.com" is https://loot.example.com), asks the server for its
    /// status and, with a saved session, who is logged in.
    pub fn connect(&mut self, address: &str) {
        let normalized = normalize(address);
        if normalized != self.url {
            self.token.clear(); // a session belongs to one server
            self.save(KEY_TOKEN, "");
        }
        self.url = normalized.clone();
        self.save(KEY_URL, &normalized);
        self.state = State::Connecting;
        self.status = None;
        self.user = None;
        self.error.clear();
        if normalized.is_empty() {
            self.state = State::Disconnected;
            return;
        }
        self.jobs.push(Job::Connect { url: normalized, token: self.token.clone() });
    }

    /// The Server tab's "Test connection": connects to the typed address if it changed, then runs the test.
    pub fn test_connection(&mut self, address: &str) {
        if address.trim().is_empty() {
            self.connection_feedback = "Enter the server address first.".into();
            return;
        }
        self.connection_feedback.clear();
        self.test = Some(None);
        if normalize(address) == self.url {
            self.jobs.push(Job::Test { url: self.url.clone(), token: self.token.clone() });
        } else {
            self.test_after = true;
            self.connect(address);
        }
    }

    /// Java `disconnect`: logs out and forgets the server.
    pub fn disconnect(&mut self) {
        if !self.token.is_empty() {
            self.jobs.push(Job::Logout { url: self.url.clone(), token: self.token.clone() });
        }
        self.token.clear();
        self.save(KEY_TOKEN, "");
        self.url.clear();
        self.save(KEY_URL, "");
        self.state = State::Disconnected;
        self.status = None;
        self.user = None;
        self.test = None;
    }

    /// The Server tab's "Log in".
    pub fn login(&mut self, ign: &str, password: &str) {
        if ign.trim().is_empty() || password.is_empty() {
            self.account_feedback = "Enter your IGN and password.".into();
            return;
        }
        self.account_feedback = "Logging in...".into();
        self.jobs.push(Job::Login {
            url: self.url.clone(),
            ign: ign.trim().to_string(),
            password: password.to_string(),
            client: self.client.clone(),
        });
    }

    /// The Server tab's "Register": only with the name the game showed.
    pub fn register(&mut self, known: Option<&str>, password: &str, role_token: &str) {
        let Some(ign) = known.filter(|k| !k.trim().is_empty()) else {
            self.account_feedback = "Enter the Nexus or your vault in-game first, so Loot Gobbler knows your name.".into();
            return;
        };
        if password.is_empty() {
            self.account_feedback = "Enter the IGN and a password (at least 8 characters) for your new account.".into();
            return;
        }
        self.account_feedback = "Registering...".into();
        self.jobs.push(Job::Register {
            url: self.url.clone(),
            ign: ign.trim().to_string(),
            password: password.to_string(),
            role_token: role_token.to_string(),
            client: self.client.clone(),
        });
    }

    /// The Server tab's "Redeem": a token for the logged-in account.
    pub fn redeem(&mut self, role_token: &str) {
        if role_token.trim().is_empty() {
            return;
        }
        self.account_feedback = "Redeeming...".into();
        self.jobs.push(Job::Redeem { url: self.url.clone(), token: self.token.clone(), role_token: role_token.to_string() });
    }

    /// The Forgot password dialog's OK: the IGN, the reset code and the new password twice.
    pub fn forgot_password(&mut self, ign: &str, code: &str, password: &str, again: &str) {
        let problem = if ign.trim().is_empty() || code.trim().is_empty() {
            Some("Enter your IGN and the reset code.".to_string())
        } else {
            new_password_problem(password, again)
        };
        if let Some(p) = problem {
            self.account_feedback = p;
            return;
        }
        self.account_feedback = "Setting the new password...".into();
        self.jobs.push(Job::Reset {
            url: self.url.clone(),
            ign: ign.trim().to_string(),
            code: code.to_string(),
            password: password.to_string(),
            client: self.client.clone(),
            forgot: true,
        });
    }

    /// The Change password dialog's OK: proven with the current password, or with a reset code (which ends every
    /// session, this one too: logged in again with the new password).
    pub fn change_password(&mut self, with_code: bool, proof: &str, password: &str, again: &str) {
        let Some(me) = self.user.clone() else { return };
        let problem = if with_code && proof.trim().is_empty() {
            Some("Enter the reset code.".to_string())
        } else if !with_code && proof.is_empty() {
            Some("Enter your current password.".to_string())
        } else {
            new_password_problem(password, again)
        };
        if let Some(p) = problem {
            self.account_feedback = p;
            return;
        }
        self.account_feedback = "Changing the password...".into();
        self.jobs.push(if with_code {
            Job::Reset {
                url: self.url.clone(),
                ign: me.ign,
                code: proof.to_string(),
                password: password.to_string(),
                client: self.client.clone(),
                forgot: false,
            }
        } else {
            Job::Change { url: self.url.clone(), token: self.token.clone(), current: proof.to_string(), password: password.to_string() }
        });
    }

    fn call(&mut self, method: &str, path: &str, body: Option<String>, tag: &str) {
        self.jobs.push(Job::Call {
            url: self.url.clone(),
            token: self.token.clone(),
            method: method.into(),
            path: path.into(),
            body,
            tag: tag.into(),
        });
    }

    /// Java `Notifications.post`: adds or replaces the entry with this key; new (the red dot) if fresh.
    pub fn post(&mut self, key: &str, title: String, text: String, fresh: bool, now: i64) {
        self.notifications.retain(|n| n.key != key);
        self.notifications.insert(0, Notification { key: key.into(), title, text, time: now });
        self.unread |= fresh;
    }

    pub fn unpost(&mut self, key: &str) {
        self.notifications.retain(|n| n.key != key);
        if self.notifications.is_empty() {
            self.unread = false;
        }
    }

    /// A registration waiting for approval, once a frame: online at its server and not logged in, it asks once a
    /// minute whether it was approved (then it is logged in).
    fn pending_tick(&mut self, now: i64) {
        let Some(p) = &self.pending else { return };
        if self.state != State::Online || self.user.is_some() || p.url != self.url || now < self.pending_at {
            return;
        }
        self.pending_at = now + PENDING_EVERY_MS;
        self.jobs.push(Job::Pending { url: p.url.clone(), key: p.key.clone(), client: self.client.clone() });
    }

    /// The waiting registration is over (approved, refused, gone, or logged in by hand).
    fn forget_pending(&mut self) {
        if self.pending.take().is_some() {
            self.save(KEY_PENDING, "");
        }
    }

    /// Java `ApprovalWatcher`, once a frame: for moderators and admins, the approval queue checked once a minute
    /// (and right after logging in); its players in the bell.
    pub fn watch(&mut self, now: i64) {
        self.reconnect_tick(now);
        self.pending_tick(now);
        let m = if self.state == State::Online { self.user.clone().filter(|u| u.at_least_moderator()) } else { None };
        let account = m.as_ref().map_or(String::new(), |u| format!("{}|{}", self.url, u.id));
        if account != self.watched {
            self.watched = account;
            self.seen.clear();
            self.unpost("approvals");
            self.check_at = now;
        }
        if m.is_some() && now >= self.check_at {
            self.check_at = now + 60_000;
            self.call("GET", "/admin/requests", None, "approvals");
        }
    }

    /// Unreachable: the saved server tried again every minute until it answers (Java only on start).
    fn reconnect_tick(&mut self, now: i64) {
        if self.state != State::Unreachable || self.url.is_empty() {
            self.reconnect_at = 0;
            return;
        }
        if self.reconnect_at == 0 {
            self.reconnect_at = now + RECONNECT_MS;
        } else if now >= self.reconnect_at {
            self.reconnect_at = 0;
            let url = self.url.clone();
            self.connect(&url);
        }
    }

    /// Java `Guildmates.load`, once a frame: logged in or the server changed: the guildmates' names (from the
    /// leaderboard) and the guild settings again; the runs asked again when their retry is due.
    pub fn mates_tick(&mut self, now: i64) {
        let online = self.state == State::Online && self.user.is_some();
        let account = if online { self.account() } else { String::new() };
        if account != self.mates.account {
            self.mates.account = account;
            self.mates.looks.clear(); // another server or account: ask again
            self.mates.retries.clear();
            self.mates.version += 1;
            if online {
                self.call("GET", "/guild/settings", None, "guild-settings");
                self.call("GET", "/guild/leaderboard", None, "mates");
            } else {
                self.mates.names.clear();
            }
        }
        let due: Vec<_> = self.mates.retries.iter().filter(|r| r.0 <= now).cloned().collect();
        self.mates.retries.retain(|r| r.0 > now);
        for (_, key, dungeon, from, to) in due {
            self.call("GET", &crate::guild::run_looks_path(&dungeon, from, to), None, &format!("looks:{from}:{to}:{key}"));
        }
    }

    /// Java `Guildmates.runLooks`: what the server has of a finished visit's guildmates; asked the first time.
    pub fn run_looks(&mut self, dungeon: &str, start: i64, duration: i64) {
        if duration <= 0 || self.state != State::Online {
            return;
        }
        let key = format!("{dungeon}/{start}");
        if self.mates.looks.contains_key(&key) {
            return;
        }
        self.mates.looks.insert(key.clone(), crate::guild::Looks::Asking);
        let (from, to) = (start, start + duration);
        self.call("GET", &crate::guild::run_looks_path(dungeon, from, to), None, &format!("looks:{from}:{to}:{key}"));
    }

    /// A run's guildmates came: kept; asked again in a while if someone who fought with you is missing (the caller
    /// says who fought, as it knows the run).
    fn looks_done(&mut self, tag: &str, result: Option<std::collections::HashMap<String, Vec<crate::guild::RunLook>>>) {
        let mut parts = tag.splitn(4, ':');
        let (_, from, to, key) = (parts.next(), parts.next(), parts.next(), parts.next().unwrap_or(""));
        let (from, to): (i64, i64) = (from.and_then(|f| f.parse().ok()).unwrap_or(0), to.and_then(|t| t.parse().ok()).unwrap_or(0));
        let again = !matches!(self.mates.looks.get(key), Some(crate::guild::Looks::Asking) | None);
        let got = match result {
            Some(r) => crate::guild::Looks::Got(r),
            None if again => self.mates.looks.get(key).cloned().unwrap_or(crate::guild::Looks::Failed), // a failed retry
            None => crate::guild::Looks::Failed,
        };
        let failed = got == crate::guild::Looks::Failed;
        self.mates.looks.insert(key.to_string(), got);
        self.mates.version += 1;
        // retry within RETRY_FOR_MS of leaving, while the views find someone awaited (they ask via `retry_looks`)
        let now = now_ms();
        if !failed && now - to + crate::guild::RETRY_MS <= crate::guild::RETRY_FOR_MS {
            let dungeon = key.rsplit_once('/').map_or("", |(d, _)| d).to_string();
            self.mates.pending_retry.push((key.to_string(), dungeon, from, to));
        }
    }

    /// The views found guildmates still awaited for this visit: ask again in RETRY_MS (Java's retry timer).
    pub fn retry_looks(&mut self, key: &str) {
        let now = now_ms();
        if let Some(i) = self.mates.pending_retry.iter().position(|r| r.0 == key) {
            let (key, dungeon, from, to) = self.mates.pending_retry.remove(i);
            self.mates.retries.push((now + crate::guild::RETRY_MS, key, dungeon, from, to));
        }
    }

    /// Java `ApprovalWatcher.update`: the queue as it is now.
    fn approvals(&mut self, pending: &[User], now: i64) {
        if self.watched.is_empty() {
            return;
        }
        if pending.is_empty() {
            self.unpost("approvals");
            return;
        }
        let mut fresh = false;
        for p in pending {
            fresh |= self.seen.insert(p.id);
        }
        let title = if pending.len() == 1 {
            format!("{} is waiting for approval", pending[0].ign)
        } else {
            format!("{} players are waiting for approval", pending.len())
        };
        let names =
            pending.iter().take(5).map(|p| p.ign.as_str()).collect::<Vec<_>>().join(", ") + if pending.len() > 5 { ", ..." } else { "" };
        let text = if pending.len() == 1 { "Accept or deny them under Server > Moderation".to_string() } else { names };
        self.post("approvals", title, text, fresh, now);
    }

    /// Java `rebuild`'s loading, once a frame: logged in as a moderator or admin (or with another role), the
    /// moderation lists are loaded afresh; an admin's item score weights and guild settings too.
    pub fn tick(&mut self) {
        let u = if self.state == State::Online { self.user.clone() } else { None };
        let m = u.as_ref().filter(|u| u.at_least_moderator());
        let key = m.map_or(String::new(), |u| format!("{}:{}", u.id, u.rank()));
        if key == self.moderation.loaded_for {
            return;
        }
        self.moderation.loaded_for = key;
        self.moderation.pending.clear();
        self.moderation.members.clear();
        self.moderation.tokens.clear();
        self.moderation.last_issued = None;
        if let Some(u) = m {
            let admin = u.at_least_admin();
            self.refresh_moderation();
            if admin {
                self.call("GET", "/scoring", None, "scoring");
                self.call("GET", "/guild/settings", None, "guild-settings");
            }
        }
    }

    /// Java `refreshModeration`: the approval queue, the members and (for admins) the unused moderator tokens.
    pub fn refresh_moderation(&mut self) {
        let Some(u) = self.user.clone().filter(|u| u.at_least_moderator()) else { return };
        self.call("GET", "/admin/requests", None, "requests");
        self.call("GET", "/admin/users", None, "users");
        if u.at_least_admin() {
            self.call("GET", "/admin/moderator-tokens", None, "tokens");
        } else {
            self.moderation.tokens.clear();
        }
    }

    /// Java `act`: an admin action; its outcome under the moderation (or the tokens), then the lists again.
    fn act(&mut self, method: &str, path: &str, body: Option<String>, tokens: bool, done: &str) {
        let line = if tokens { &mut self.moderation.tokens_feedback } else { &mut self.moderation.feedback };
        *line = "Working...".into();
        self.call(method, path, body, &format!("act:{}:{done}", if tokens { "tokens" } else { "moderation" }));
    }

    pub fn accept(&mut self, id: i64, ign: &str) {
        self.act("POST", &format!("/admin/requests/{id}/accept"), None, false, &format!("{ign} can log in now."));
    }

    pub fn deny(&mut self, id: i64, ign: &str) {
        self.act("POST", &format!("/admin/requests/{id}/deny"), None, false, &format!("{ign}'s registration was denied."));
    }

    /// Demotes: to "user" (a member again) or "moderator".
    pub fn set_role(&mut self, id: i64, ign: &str, role: &str) {
        let done = if role == "user" { format!("{ign} is a member again.") } else { format!("{ign} is a moderator now.") };
        let body = crate::gson_out::Obj::new().str("role", role).end();
        self.act("PATCH", &format!("/admin/users/{id}/role"), Some(body), false, &done);
    }

    pub fn remove(&mut self, id: i64, ign: &str) {
        self.act("DELETE", &format!("/admin/users/{id}"), None, false, &format!("{ign} was removed."));
    }

    /// Java `resetPasswordFor`: a reset code for a member, shown once.
    pub fn reset_code_for(&mut self, id: i64) {
        self.moderation.feedback = "Making a reset code...".into();
        self.call("POST", &format!("/admin/users/{id}/password-reset"), None, "reset-code");
    }

    /// Java `createToken`: a moderator token for someone, valid for `hours`.
    pub fn create_token(&mut self, note: &str, hours: i32) {
        self.moderation.tokens_feedback = "Creating...".into();
        let body = crate::gson_out::Obj::new().str("note", note.trim()).int("validHours", hours).end();
        self.call("POST", "/admin/moderator-tokens", Some(body), "create-token");
    }

    pub fn revoke_token(&mut self, id: i64) {
        if self.moderation.last_issued.as_ref().is_some_and(|t| t.id == id) {
            self.moderation.last_issued = None;
        }
        self.act("DELETE", &format!("/admin/moderator-tokens/{id}"), None, true, "Token revoked.");
    }

    /// Java `saveScoring`: the item score weights (each 0 to 1, checked by the tab).
    pub fn save_scoring(&mut self, w: ScoreWeights) {
        self.moderation.scoring_feedback = "Saving...".into();
        let body = format!("{{\"feedPower\":{},\"difficulty\":{},\"rarity\":{}}}", num(w.feed_power), num(w.difficulty), num(w.rarity));
        self.call("PUT", "/admin/scoring", Some(body), "put-scoring");
    }

    /// Java `saveGuild`: the guild's baseline HPM (1 to 1000, checked by the tab); its webhooks kept.
    pub fn save_guild(&mut self, baseline_hpm: f64) {
        self.moderation.guild_feedback = "Saving...".into();
        self.call("PUT", "/admin/guild/settings", Some(format!("{{\"baselineHpm\":{}}}", num(baseline_hpm))), "put-guild");
    }

    /// The guild's Discord webhooks (checked by the tab); its baseline kept.
    pub fn save_guild_hooks(&mut self, hooks: &[crate::discord::Hook]) {
        self.moderation.hooks_feedback = "Saving...".into();
        let body = format!("{{\"discordWebhooks\":{}}}", crate::discord::hooks_value(hooks));
        self.call("PUT", "/admin/guild/settings", Some(body), "put-hooks");
    }

    /// A call's answer, by its tag.
    fn called(&mut self, path: &str, tag: &str, result: Result<Option<Json>, Error>) {
        let j = match result {
            Err(e) => {
                if e.status() == 401 && !path.starts_with("/auth/") {
                    self.signed_out(); // session expired or revoked
                }
                let m = &mut self.moderation;
                match tag.split(':').collect::<Vec<_>>().as_slice() {
                    ["requests" | "users" | "tokens" | "reset-code"] | ["act", "moderation", ..] => m.feedback = e.message(),
                    ["create-token"] | ["act", "tokens", ..] => m.tokens_feedback = e.message(),
                    ["put-scoring"] => m.scoring_feedback = e.message(),
                    ["put-guild"] => m.guild_feedback = e.message(),
                    ["put-hooks"] => m.hooks_feedback = e.message(),
                    _ => {}
                }
                if tag.starts_with("act:") {
                    self.refresh_moderation();
                }
                match tag {
                    // Java shows the error in both
                    "board" | "drops" => {
                        self.guild.failed = true;
                        self.guild.board = Some(Err(e.clone()));
                        self.guild.drops = Some(Err(e));
                        self.guild_loaded();
                    }
                    "board-caravan" => {
                        self.guild.board = self.guild.board_wait.take().map(Ok);
                        self.guild_loaded();
                    }
                    // servers from before seasons know no such range: the all-time caravan (until the next start)
                    "caravan" if e.code() == "bad_request" && !self.caravan_all_time => {
                        self.caravan_all_time = true;
                        self.call("GET", "/guild/caravan?range=all", None, "caravan");
                    }
                    "caravan" => self.caravan_done(Err(e)),
                    "droplog" => self.guild.log.failed(now_ms()),
                    "seasons" => {
                        // again in a while
                        self.seasons_sent.clear();
                        self.seasons_next_at = now_ms() + SEASONS_RETRY_MS;
                    }
                    "reports" => self.reports_at = now_ms() + REPORTS_EVERY_MS,
                    // not taken: those runs are sent again (an old server without it: never, this session)
                    t if t.starts_with("sightings:") => {
                        self.sightings_busy = false;
                        if e.status() == 404 {
                            self.sightings_upto = i64::MAX;
                        } else {
                            self.sightings_upto = t[10..].parse().unwrap_or(0);
                        }
                    }
                    "daily" => {
                        self.guild_daily = Some(Err(if e.status() == 404 {
                            "The server is too old for this; it needs an update.".into()
                        } else {
                            e.message()
                        }));
                        self.daily_version += 1;
                    }
                    "together" => {
                        self.guild_together = Some(Err(if e.status() == 404 {
                            "The server is too old for this; it needs an update.".into()
                        } else {
                            e.message()
                        }));
                        self.together_version += 1;
                    }
                    t if t.starts_with("report:") => {
                        self.report_feedback = e.message();
                        self.reports_version += 1;
                    }
                    "upe" => self.upe_done(Err(e)),
                    t if t.starts_with("gupe:") => self.gupe_done(t[5..].parse().unwrap_or(0), None),
                    "pg-caravan" | "pg-maps" | "pg-facts" => self.profile_guild_done(tag, Err(e)),
                    t if t.starts_with("looks:") => self.looks_done(t, None),
                    "questmaps" => self.maps_done(Err(e), now_ms()),
                    t if t.starts_with("member:") => {
                        if let Some((id, shown)) = &mut self.guild.member
                            && t == format!("member:{id}")
                        {
                            *shown = Some(Err(e));
                            self.guild.version += 1;
                        }
                    }
                    _ => {}
                }
                return;
            }
            Ok(j) => j.unwrap_or(Json::Null),
        };
        let m = &mut self.moderation;
        match tag {
            "requests" => {
                m.pending = users_of(&j, "users");
                let pending = m.pending.clone();
                self.approvals(&pending, now_ms()); // the bell follows accepts and denies
            }
            "approvals" => {
                let pending = users_of(&j, "users");
                self.approvals(&pending, now_ms());
            }
            "users" => m.members = users_of(&j, "users"),
            "tokens" => {
                m.tokens = match j.get("tokens") {
                    Some(Json::Array(a)) => a
                        .iter()
                        .map(|t| OpenToken {
                            id: long(t.get("id")),
                            note: text(t.get("note")),
                            created_by: text(t.get("createdBy")),
                            created_at: long(t.get("createdAt")),
                            expires_at: t.get("expiresAt").filter(|v| !matches!(v, Json::Null)).map(|v| long(Some(v))),
                        })
                        .collect(),
                    _ => Vec::new(),
                }
            }
            "reset-code" => {
                let rc = ResetCode { code: text(j.get("code")), ign: text(j.get("ign")), expires_at: long(j.get("expiresAt")) };
                m.feedback = format!("Reset code made for {}.", rc.ign);
                m.reset_code = Some(rc);
            }
            "create-token" => {
                m.last_issued = Some(IssuedToken {
                    id: long(j.get("id")),
                    token: text(j.get("token")),
                    note: text(j.get("note")),
                    expires_at: long(j.get("expiresAt")),
                });
                m.clear_note = true;
                m.tokens_feedback.clear();
                self.refresh_moderation();
            }
            "board" => {
                let board = crate::guild::leaderboard_of(&j);
                if board.members.iter().all(|m| m.tally.is_empty()) && !board.members.is_empty() {
                    // servers from before item scores: the all-time caravan's tallies stand in
                    self.guild.board_wait = Some(board);
                    self.call("GET", "/guild/caravan?range=all", None, "board-caravan");
                } else {
                    if !self.guild.failed {
                        self.guild.board = Some(Ok(board));
                    }
                    self.guild_loaded();
                }
            }
            "board-caravan" => {
                let c = crate::guild::caravan_of(&j);
                if let Some(mut board) = self.guild.board_wait.take() {
                    for m in &mut board.members {
                        if let Some(cm) = c.members.iter().find(|cm| cm.id == m.id) {
                            m.tally = if cm.tally.is_empty() {
                                cm.items
                                    .iter()
                                    .map(|it| crate::guild::Tally {
                                        item_id: it.item_id,
                                        r#where: it.r#where.clone(),
                                        enchants: it.enchants,
                                        count: 1,
                                    })
                                    .collect()
                            } else {
                                cm.tally.clone()
                            };
                        }
                    }
                    if !self.guild.failed {
                        self.guild.board = Some(Ok(board));
                    }
                }
                self.guild_loaded();
            }
            "caravan" => {
                // kept for the next start, with whose it is
                let account = format!("{}|{}", self.url, self.user.as_ref().map_or(0, |u| u.id));
                self.guild.caravan_saved = Some(format!("{{\"key\":{},\"caravan\":{}}}", crate::gson_out::string(&account), j.write()));
                self.guild.caravan_dirty = true;
                self.caravan_done(Ok(crate::guild::caravan_of(&j)))
            }
            "droplog" => {
                let account = format!("{}|{}", self.url, self.user.as_ref().map_or(0, |u| u.id));
                if self.guild.log.take(&account, &j, now_ms())
                    && let Some(raw) = &self.guild.caravan_raw
                {
                    let mut c = raw.clone();
                    self.guild.log.fill(&mut c);
                    self.guild.add_unsent(&mut c);
                    self.guild.caravan = Some(Ok(c));
                    self.guild.version += 1;
                }
            }
            "seasons" => {
                // a season the server had not known may have started: the caravan of the season again
                let start = long(j.get("current").and_then(|c| c.get("start")));
                if matches!(&self.guild.caravan_raw, Some(c) if c.season.start != start) {
                    self.caravan_load();
                }
            }
            "seasons_all" => {
                self.guild.seasons = match j.get("seasons") {
                    Some(Json::Array(a)) => a
                        .iter()
                        .map(|x| crate::guild::KnownSeason { id: long(x.get("id")), name: text(x.get("name")), end: long(x.get("end")) })
                        .filter(|x| x.id > 0 && x.end > 0)
                        .collect(),
                    _ => Vec::new(),
                };
                self.guild.version += 1;
            }
            "daily" => {
                self.guild_daily = Some(Ok(crate::playbag::daily_of(&j)));
                self.daily_version += 1;
            }
            "together" => {
                let me = self.user.as_ref().map(|u| u.ign.to_lowercase()).unwrap_or_default();
                self.guild_together = Some(Ok(crate::playbag::together_of(&j, &me)));
                self.together_version += 1;
            }
            t if t.starts_with("sightings:") => {
                self.sightings_busy = false;
                self.reports = crate::reports::reports_of(&j);
                self.flagged = crate::reports::flagged_of(&j);
                self.reports_from = self.account_key();
                self.reports_version += 1;
            }
            t if t == "reports" || t.starts_with("report:") => {
                self.reports = crate::reports::reports_of(&j);
                self.flagged = crate::reports::flagged_of(&j);
                self.reports_from = self.account_key();
                if let Some(done) = t.strip_prefix("report:") {
                    self.report_feedback = done.into();
                }
                self.reports_version += 1;
            }
            "animal" => {
                self.guild.animal_vote = Some(crate::guild::animal_vote_of(&j));
                self.guild.version += 1;
            }
            "upe" => self.upe_done(Ok(crate::guild::upe_board_of(&j))),
            t if t.starts_with("gupe:") => self.gupe_done(t[5..].parse().unwrap_or(0), Some(crate::guild::guild_upe_of(&j))),
            "pg-caravan" | "pg-maps" | "pg-facts" => self.profile_guild_done(tag, Ok(j)),
            "mates" => {
                let me = self.user.as_ref().map_or(-1, |u| u.id);
                let board = crate::guild::leaderboard_of(&j);
                self.mates.names = board.members.iter().filter(|m| m.id != me).map(|m| m.ign.to_lowercase()).collect();
                self.mates.version += 1;
            }
            t if t.starts_with("looks:") => {
                let looks = crate::guild::run_looks_of(&j);
                self.looks_done(t, Some(looks));
            }
            "questmaps" => self.maps_done(Ok(crate::guild::quest_maps_of(&j)), now_ms()),
            "drops" => {
                if !self.guild.failed {
                    self.guild.drops = Some(Ok(crate::guild::drops_of(&j)));
                }
                self.guild_loaded();
            }
            t if t.starts_with("member:") => {
                if let Some((id, shown)) = &mut self.guild.member
                    && t == format!("member:{id}")
                {
                    *shown = Some(Ok(crate::guild::profile_of(&j)));
                    self.guild.version += 1;
                }
            }
            "scoring" | "put-scoring" => {
                self.weights = weights_of(&j);
                self.loaded += 1;
                if tag == "put-scoring" {
                    self.moderation.scoring_feedback = "Saved. The Guild tab shows the new scores.".into();
                }
            }
            "guild-settings" | "put-guild" | "put-hooks" => {
                self.guild_settings = GuildSettings {
                    baseline_hpm: double(j.get("baselineHpm"), 50.0),
                    discord_webhooks: j.get("discordWebhooks").map_or_else(Vec::new, crate::discord::hooks_of),
                };
                self.loaded += 1;
                if tag == "put-guild" {
                    self.moderation.guild_feedback = "Saved. Everyone's dungeon details use it.".into();
                }
                if tag == "put-hooks" {
                    self.moderation.hooks_feedback = "Saved. Everyone's shared loot goes there too.".into();
                }
            }
            t => {
                if let Some(rest) = t.strip_prefix("act:") {
                    let (which, done) = rest.split_once(':').unwrap_or((rest, ""));
                    if which == "tokens" {
                        m.tokens_feedback = done.into();
                    } else {
                        m.feedback = done.into();
                    }
                    self.refresh_moderation();
                }
            }
        }
    }

    /// Java `GuildPanel.refresh`: the item score weights, the leaderboard and the recent drops (logged out: nothing).
    pub fn guild_refresh(&mut self) {
        if self.user.is_none() || self.state != State::Online {
            self.guild.board = None;
            self.guild.drops = None;
            return;
        }
        self.call("GET", "/scoring", None, "scoring");
        self.caravan_load();
        self.upe_load();
        self.maps_load();
        if self.guild.loading > 0 {
            return;
        }
        self.guild.loading = 2;
        self.guild.failed = false;
        self.call("GET", "/guild/leaderboard", None, "board");
        self.call("GET", "/guild/drops?limit=100", None, "drops");
    }

    /// Once a frame: the guild's drop log brought up to date on this PC, a page at a time (every few seconds while
    /// more are waiting, else once a minute).
    /// The game's seasons (from its missions) told to the server, whenever they or the account change: so it knows
    /// when each season ends and the next begins.
    pub fn seasons_tick(&mut self, seasons: &[crate::missions::Season], now: i64) {
        if self.user.is_none() || self.state != State::Online || seasons.is_empty() || now < self.seasons_next_at {
            return;
        }
        let rows = seasons.iter().filter(|s| s.end_date > 0 && s.available != 0).map(|s| {
            crate::gson_out::Obj::new().int("id", s.id as i64).str("name", s.name.as_deref().unwrap_or("")).int("endDate", s.end_date).end()
        });
        let body = crate::gson_out::Obj::new().raw("seasons", Some(crate::gson_out::array(rows))).end();
        let sent = format!("{}|{}|{body}", self.url, self.user.as_ref().map_or(0, |u| u.id));
        if sent == self.seasons_sent {
            return;
        }
        self.seasons_sent = sent;
        self.call("POST", "/seasons", Some(body), "seasons");
    }

    /// "server|account": whose the reports are.
    /// You are in another guild now (and the server knows): the guildmates, who plays with whom, the days, the
    /// caravan and your guild on the Profile page are asked afresh.
    pub fn guild_changed(&mut self) {
        self.mates.account.clear();
        self.together_from.clear();
        self.daily_from.clear();
        self.guild.caravan_stale = true;
        self.profile_guild.stale = true;
        self.moderation.loaded_for.clear(); // who is in your guild, in the moderation
    }

    fn account_key(&self) -> String {
        format!("{}|{}", self.url, self.user.as_ref().map_or(0, |u| u.id))
    }

    /// Once a frame: the cheater reports asked every few minutes (at once for another server or account); logged out,
    /// none shown.
    pub fn reports_tick(&mut self, now: i64) {
        if self.user.is_none() || self.state != State::Online {
            if !self.reports.is_empty() || !self.flagged.is_empty() {
                self.reports.clear();
                self.flagged.clear();
                self.reports_version += 1;
            }
            return;
        }
        let key = self.account_key();
        if key != self.reports_from && (!self.reports.is_empty() || !self.flagged.is_empty()) {
            self.reports.clear();
            self.flagged.clear();
            self.reports_version += 1;
        }
        if key != self.reports_from || now >= self.reports_at {
            self.reports_from = key;
            self.reports_at = now + REPORTS_EVERY_MS;
            self.call("GET", "/reports", None, "reports");
        }
    }

    /// The whole guild's who plays with whom, asked when shown: at once for another server or account, else every few
    /// minutes (the server keeps it until a member's runs change).
    pub fn together_load(&mut self, most: usize) {
        if self.user.is_none() || self.state != State::Online {
            return;
        }
        let key = self.account_key();
        let now = now_ms();
        if key == self.together_from && now < self.together_at {
            return;
        }
        if key != self.together_from {
            self.guild_together = None;
        }
        self.together_from = key;
        self.together_at = now + REPORTS_EVERY_MS;
        self.call("GET", &format!("/guild/together?range=all&most={most}"), None, "together");
    }

    /// The guild's dungeons per day over the last `days`, counted in your time zone (`tz`: minutes east of UTC),
    /// asked when shown: at once for another server, account or span, else every few minutes.
    pub fn daily_load(&mut self, days: usize, tz: i32) {
        if self.user.is_none() || self.state != State::Online {
            return;
        }
        let key = format!("{}|{days}|{tz}", self.account_key());
        let now = now_ms();
        if key == self.daily_from && now < self.daily_at {
            return;
        }
        if key != self.daily_from {
            self.guild_daily = None;
        }
        self.daily_from = key;
        self.daily_at = now + REPORTS_EVERY_MS;
        self.call("GET", &format!("/guild/daily?days={days}&tz={tz}"), None, "daily");
    }

    /// The potential cheaters your runs showed, sent to the server (all of them once per server and account, then
    /// each new run's), so every member's Gobbler knows them.
    pub fn sightings_tick(&mut self, runs: &[crate::dps_history::Run]) {
        if self.user.is_none() || self.state != State::Online || self.sightings_busy {
            return;
        }
        let key = self.account_key();
        if key != self.sightings_from {
            self.sightings_from = key;
            self.sightings_upto = 0;
        }
        // nothing newer than what was sent
        if runs.iter().all(|r| r.start <= self.sightings_upto) {
            return;
        }
        let before = self.sightings_upto;
        let (list, upto) = crate::reports::sightings(runs, before, 500);
        self.sightings_upto = upto;
        if list.is_empty() {
            return;
        }
        let items = list
            .iter()
            .map(|(ign, at, dungeon)| crate::gson_out::Obj::new().str("ign", ign).int("runAt", *at).str("dungeon", dungeon).end());
        let body = crate::gson_out::Obj::new().raw("sightings", Some(crate::gson_out::array(items))).end();
        self.sightings_busy = true;
        self.call("POST", "/sightings", Some(body), &format!("sightings:{before}"));
    }

    /// Whether members' Gobblers saw a player as a potential cheater.
    pub fn flagged(&self, ign: &str) -> Option<&crate::reports::Flagged> {
        self.flagged.get(&ign.to_lowercase())
    }

    /// Whether a player was reported, by any member.
    pub fn reported(&self, ign: &str) -> Option<&crate::reports::Reported> {
        self.reports.get(&ign.to_lowercase())
    }

    /// Whether you can clear a player's reports (moderators and admins).
    pub fn moderates(&self) -> bool {
        self.user.as_ref().is_some_and(|u| u.role == "moderator" || u.role == "admin")
    }

    /// Report a player as a cheater (why, and in which dungeon); made again, it replaces your report.
    pub fn report_cheater(&mut self, ign: &str, reason: &str, dungeon: &str) {
        if !crate::reports::reportable(ign) {
            self.report_feedback = "Not a player's name.".into();
            return;
        }
        self.report_feedback = "Reporting...".into();
        let body = crate::gson_out::Obj::new().str("ign", ign).str("reason", reason.trim()).str("dungeon", dungeon).end();
        self.call("POST", "/reports", Some(body), &format!("report:Reported {ign}."));
    }

    /// Your report of a player taken back.
    pub fn withdraw_report(&mut self, ign: &str) {
        if crate::reports::reportable(ign) {
            self.call("DELETE", &format!("/reports/{ign}"), None, &format!("report:Your report of {ign} was taken back."));
        }
    }

    /// Every report of a player removed (moderators).
    pub fn clear_reports(&mut self, ign: &str) {
        if crate::reports::reportable(ign) {
            self.call("DELETE", &format!("/admin/reports/{ign}"), None, &format!("report:{ign}'s reports were cleared."));
        }
    }

    pub fn drop_log_tick(&mut self, now: i64) {
        // the season over: the new one's caravan (starting at 0), once
        if let Some(c) = &self.guild.caravan_raw
            && c.season.end > 0
            && now >= c.season.end
            && self.guild.season_reload != c.season.end
            && self.state == State::Online
        {
            self.guild.season_reload = c.season.end;
            self.caravan_load();
        }
        let log = &mut self.guild.log;
        if self.user.is_none() || self.state != State::Online || log.loading || now < log.next_at {
            return;
        }
        log.loading = true;
        log.asked = log.after;
        let path = log.path();
        self.call("GET", &path, None, "droplog");
    }

    /// The caravan kept from last time (`guild_caravan.json`), if it is the same account's as the drop log: shown at
    /// once, with the drop log's items, until the server's answer comes.
    pub fn caravan_import(&mut self, dir: &std::path::Path) {
        let Ok(t) = std::fs::read_to_string(dir.join(crate::drop_log::CARAVAN_FILE)) else { return };
        let Ok(j) = lg_world::json::parse(&t) else { return };
        if text(j.get("key")) != self.guild.log.account() || self.guild.log.key.is_empty() {
            return;
        }
        let Some(c) = j.get("caravan") else { return };
        let raw = crate::guild::caravan_of(c);
        let mut shown = raw.clone();
        self.guild.log.fill(&mut shown);
        self.guild.add_unsent(&mut shown);
        self.guild.caravan_raw = Some(raw);
        self.guild.caravan = Some(Ok(shown));
        self.guild.version += 1;
    }

    /// Java `CaravanView.load`: the guild's loot caravan (all time); asked while loading: once more afterwards.
    /// The vote for the caravan's animal (the palette asks when it opens).
    pub fn animal_load(&mut self) {
        if self.user.is_some() && self.state == State::Online {
            self.call("GET", "/guild/animal", None, "animal");
        }
    }

    /// Your vote for the animal to pull the caravan next (0 ox, 1 horse, 2 llama, 3 camel).
    pub fn animal_vote(&mut self, animal: i32) {
        if self.user.is_some() && self.state == State::Online {
            let body = crate::gson_out::Obj::new().int("animal", i64::from(animal)).end();
            self.call("POST", "/guild/animal/vote", Some(body), "animal");
        }
    }

    pub fn caravan_load(&mut self) {
        if self.guild.caravan_loading {
            self.guild.caravan_again = true;
            return;
        }
        self.guild.caravan_stale = false;
        if self.user.is_none() || self.state != State::Online {
            // the one kept from last time stays while connecting
            if self.guild.caravan_raw.is_none() {
                self.guild.caravan = None;
            }
            self.guild.version += 1;
            return;
        }
        self.guild.caravan_loading = true;
        let range = if self.caravan_all_time { "all" } else { "season" };
        self.call("GET", &format!("/guild/caravan?range={range}"), None, "caravan");
        // the seasons known (the past ones' caravans), with each load
        self.call("GET", "/seasons", None, "seasons_all");
    }

    /// The guild's game mode runs, to compare them; asked while loading: once more afterwards.
    pub fn upe_load(&mut self) {
        if self.guild.upe_loading {
            self.guild.upe_again = true;
            return;
        }
        if self.user.is_none() || self.state != State::Online {
            self.guild.upe = None;
            self.guild.version += 1;
            return;
        }
        self.guild.upe_loading = true;
        self.call("GET", "/guild/upe/runs", None, "upe");
    }

    fn upe_done(&mut self, b: Result<crate::guild::UpeBoard, Error>) {
        self.guild.upe_loading = false;
        self.guild.upe = Some(b);
        self.guild.version += 1;
        if std::mem::take(&mut self.guild.upe_again) {
            self.upe_load();
        }
    }

    fn caravan_done(&mut self, mut c: Result<crate::guild::Caravan, Error>) {
        self.guild.caravan_loading = false;
        // the server down or out of reach: the last caravan known kept (new data shown once it answers again)
        let unreachable = matches!(&c, Err(e) if e.status() == 0 || e.status() >= 500);
        self.guild.caravan_offline = unreachable;
        if unreachable && matches!(self.guild.caravan, Some(Ok(_))) {
            self.guild.version += 1;
            if std::mem::take(&mut self.guild.caravan_again) {
                self.caravan_load();
            }
            return;
        }
        if let Ok(c) = &mut c {
            self.guild.caravan_raw = Some(c.clone());
            self.guild.log.fill(c);
            self.guild.add_unsent(c);
        }
        self.guild.caravan = Some(c);
        self.guild.version += 1;
        if std::mem::take(&mut self.guild.caravan_again) {
            self.caravan_load();
        }
    }

    /// Java `QuestMapView.load`: the current quest map and the last 20.
    pub fn maps_load(&mut self) {
        if self.guild.maps_loading {
            self.guild.maps_again = true;
            return;
        }
        self.guild.maps_stale = false;
        if self.user.is_none() || self.state != State::Online {
            self.guild.quest_maps = None;
            self.guild.version += 1;
            return;
        }
        self.guild.maps_loading = true;
        self.call("GET", "/guild/questmaps?limit=20", None, "questmaps");
    }

    fn maps_done(&mut self, r: Result<crate::guild::QuestMaps, Error>, now: i64) {
        self.guild.maps_loading = false;
        if let Ok(m) = &r {
            self.guild.skew = m.now - now;
        }
        self.guild.quest_maps = Some(r);
        self.guild.keep_pending(now);
        self.guild.version += 1;
        if std::mem::take(&mut self.guild.maps_again) {
            self.maps_load();
        }
    }

    /// Java `GuildUpe`, once a frame with the trades still waiting (`checking`): each is asked about every 15 s
    /// (not while logged out, which does not count as waiting).
    pub fn gupe_tick(&mut self, checking: &[crate::upe::Trade], now: i64) {
        let g = &mut self.gupe;
        g.waiting.retain(|(t, _, _)| checking.iter().any(|c| c.at == t.at && c.char_id == t.char_id));
        for t in checking {
            if !g.waiting.iter().any(|(w, _, _)| w.at == t.at && w.char_id == t.char_id) {
                g.waiting.push((t.clone(), now + crate::guild::ASK_EVERY_MS, 0));
            }
        }
        let online = self.user.is_some() && self.state == State::Online;
        let mut asks = Vec::new();
        for (t, next, _) in &mut self.gupe.waiting {
            if *next > now {
                continue;
            }
            *next = now + crate::guild::ASK_EVERY_MS;
            if online {
                asks.push(t.at);
            }
        }
        for at in asks {
            self.call("GET", &format!("/guild/upe?since={}", at - crate::guild::REPORT_WAIT_MS), None, &format!("gupe:{at}"));
        }
    }

    fn gupe_done(&mut self, at: i64, members: Option<Vec<(String, Vec<crate::guild::ReportedTrade>)>>) {
        let Some(members) = members else { return }; // asked again in 15 s
        let g = &mut self.gupe;
        let Some(i) = g.waiting.iter().position(|(t, _, _)| t.at == at) else { return };
        let decided = match crate::guild::verdict(&g.waiting[i].0, &members) {
            Some(v) => Some(v),
            None => {
                g.waiting[i].2 += crate::guild::ASK_EVERY_MS;
                (g.waiting[i].2 >= crate::guild::REPORT_WAIT_MS).then(|| {
                    let p = &g.waiting[i].0.partner;
                    (
                        false,
                        Some(format!(
                            "no trade report from {p} (not playing a gUPE in your Loot Gobbler guild, or Loot Gobbler was not running)"
                        )),
                    )
                })
            }
        };
        if let Some((ok, why)) = decided {
            let (t, _, _) = g.waiting.remove(i);
            g.verdicts.push((t.char_id, t.at, ok, why));
        }
    }

    /// Java `ProfileView.loadGuild`: your wagon (all time), the current quest map and the guild's facts of the last
    /// 3 days (optional: older servers do not know them).
    pub fn profile_guild_load(&mut self) {
        let g = &mut self.profile_guild;
        if !g.waiting.is_empty() {
            g.again = true;
            return;
        }
        g.stale = false;
        if self.user.is_none() || self.state != State::Online {
            g.name = None;
            g.wagon = None;
            g.map = None;
            g.facts.clear();
            g.friends = None;
            g.note = Some("Log in to a server in the Server tab to see your guild here.".into());
            g.error = None;
            g.version += 1;
            return;
        }
        g.waiting = vec!["pg-caravan", "pg-maps", "pg-facts"];
        g.got = Default::default();
        self.call("GET", "/guild/caravan?range=all", None, "pg-caravan");
        self.call("GET", "/guild/questmaps?limit=1", None, "pg-maps");
        self.call("GET", "/guild/facts?days=3", None, "pg-facts");
    }

    fn profile_guild_done(&mut self, tag: &str, j: Result<Json, Error>) {
        let me = self.user.clone();
        let g = &mut self.profile_guild;
        g.waiting.retain(|t| *t != tag);
        match (tag, j) {
            ("pg-caravan", Ok(j)) => g.got.0 = Some(crate::guild::caravan_of(&j)),
            ("pg-maps", Ok(j)) => g.got.1 = Some(crate::guild::quest_maps_of(&j)),
            ("pg-facts", Ok(j)) => g.got.2 = Some(crate::guild::facts_of(&j)),
            ("pg-facts", Err(_)) => {}
            (_, Err(e)) => g.got.3 = Some(e),
            _ => {}
        }
        if !g.waiting.is_empty() {
            return;
        }
        let (caravan, maps, facts, err) = std::mem::take(&mut g.got);
        (g.facts, g.friends) = facts.unwrap_or_default();
        match (err, caravan, maps, me) {
            (Some(e), ..) => {
                g.name = None;
                g.wagon = None;
                g.map = None;
                g.note = None;
                g.error = Some(e);
            }
            (None, Some(c), Some(q), Some(me)) => {
                let mine = c.members.iter().find(|m| m.id == me.id).cloned();
                g.wagon = Some(mine.unwrap_or(crate::guild::CaravanMember { id: me.id, ign: me.ign.clone(), ..Default::default() }));
                g.name = Some(c.guild);
                g.map = q.current;
                g.note = None;
                g.error = None;
            }
            _ => {}
        }
        g.version += 1;
        if std::mem::take(&mut g.again) {
            self.profile_guild_load();
        }
    }

    /// Java `openMember`: a player's profile.
    pub fn open_member(&mut self, id: i64) {
        self.guild.member = Some((id, None));
        self.guild.version += 1;
        self.call("GET", &format!("/guild/members/{id}"), None, &format!("member:{id}"));
    }

    /// One of the guild's two loads is in (Java `allOf`): then the member shown is loaded again.
    fn guild_loaded(&mut self) {
        self.guild.loading = self.guild.loading.saturating_sub(1);
        self.guild.version += 1;
        if self.guild.loading == 0
            && let Some((id, _)) = self.guild.member
        {
            self.call("GET", &format!("/guild/members/{id}"), None, &format!("member:{id}"));
        }
    }

    /// Java `logout`.
    pub fn logout(&mut self) {
        self.account_feedback.clear();
        if !self.token.is_empty() {
            self.jobs.push(Job::Logout { url: self.url.clone(), token: self.token.clone() });
        }
        self.signed_out();
    }

    /// Java `signedOut`: the session is gone.
    pub fn signed_out(&mut self) {
        self.token.clear();
        self.save(KEY_TOKEN, "");
        self.user = None;
    }

    /// An answer from the network thread. The sync's answers (data, uploads) are handed back for it; a 401 there
    /// means the session expired or was revoked.
    pub fn done(&mut self, d: Done) -> Option<Done> {
        match d {
            Done::Connect { url, status, me } => {
                if url != self.url {
                    return None; // another address meanwhile
                }
                match status {
                    Ok(s) => {
                        self.status = Some(s);
                        self.state = State::Online;
                        match me {
                            Some(Ok(u)) => self.user = Some(u),
                            // an expired session just means "log in again"
                            Some(Err(e)) if e.status() == 401 => self.signed_out(),
                            _ => {}
                        }
                    }
                    Err(e) => {
                        self.state = State::Unreachable;
                        self.error = e.message();
                    }
                }
                if std::mem::take(&mut self.test_after) {
                    self.jobs.push(Job::Test { url: self.url.clone(), token: self.token.clone() });
                }
                None
            }
            Done::Test { url, result } => {
                if url != self.url {
                    return None;
                }
                match &result {
                    Ok(r) => {
                        self.status = Some(r.status.clone());
                        self.state = State::Online;
                        self.error.clear();
                        if r.session_sent && r.user.is_none() {
                            self.signed_out(); // the server no longer knows the session
                        } else if let Some(u) = &r.user {
                            self.user = Some(u.clone());
                        }
                    }
                    Err(e) => {
                        self.state = State::Unreachable;
                        self.error = e.message();
                    }
                }
                self.test = Some(Some(result.map_err(|e| e.message())));
                None
            }
            Done::Login { url, result } => {
                match result {
                    Err(e) => self.account_feedback = e.message(),
                    Ok((token, user)) if url == self.url => {
                        if self.pending.as_ref().is_some_and(|p| p.url == url && p.ign.eq_ignore_ascii_case(&user.ign)) {
                            self.forget_pending();
                        }
                        self.token = token.clone();
                        self.save(KEY_TOKEN, &token);
                        self.user = Some(user);
                        self.clear_password = true;
                        self.account_feedback.clear();
                    }
                    Ok(_) => {}
                }
                None
            }
            Done::Register { url, result, pending_key } => {
                match result {
                    Err(e) => self.account_feedback = e.message(),
                    Ok((token, user)) => {
                        if token.is_none() && !pending_key.is_empty() {
                            // kept to be logged in once approved
                            let p = Pending { url: url.clone(), ign: user.ign.clone(), key: pending_key };
                            self.save(KEY_PENDING, &format!("{}\t{}\t{}", p.url, p.ign, p.key));
                            self.pending = Some(p);
                            self.pending_at = now_ms() + PENDING_EVERY_MS;
                        }
                        self.clear_password = true;
                        self.clear_register_token = true;
                        if let Some(t) = token.filter(|_| url == self.url) {
                            self.token = t.clone();
                            self.save(KEY_TOKEN, &t);
                            self.user = Some(user.clone());
                        }
                        self.account_feedback = if user.status == "active" {
                            String::new()
                        } else if self.pending.is_some() {
                            format!("Registered. Once a moderator or admin accepts {}, you are logged in by yourself.", user.ign)
                        } else {
                            format!("Registered. A moderator or admin needs to accept {} before you can log in.", user.ign)
                        };
                    }
                }
                None
            }
            Done::Pending { url, key, result } => {
                if self.pending.as_ref().is_none_or(|p| p.key != key) {
                    return None; // forgotten meanwhile
                }
                let now = now_ms();
                match result {
                    Ok(None) => {} // still waiting
                    Ok(Some((token, user))) => {
                        self.forget_pending();
                        if url == self.url && self.user.is_none() {
                            self.token = token.clone();
                            self.save(KEY_TOKEN, &token);
                            self.account_feedback.clear();
                            let text = format!("{} was accepted. You are logged in now.", user.ign);
                            self.user = Some(user);
                            self.post("registration", "Account approved".into(), text, true, now);
                        }
                    }
                    Err(e) if e.status() == 410 => {
                        self.forget_pending();
                        self.post(
                            "registration",
                            "Registration not approved".into(),
                            "A moderator or admin did not accept your registration.".into(),
                            true,
                            now,
                        );
                    }
                    Err(e) if e.status() == 404 => self.forget_pending(), // used, expired or unknown: log in by hand
                    Err(_) => {}                                          // unreachable and the like: asked again later
                }
                None
            }
            Done::Password { url, forgot, result } => {
                match result {
                    Err(e) => {
                        if e.status() == 401 && !forgot {
                            self.signed_out();
                        }
                        self.account_feedback = e.message();
                    }
                    Ok(session) => {
                        if let Some((token, user)) = session.filter(|_| url == self.url) {
                            self.token = token.clone();
                            self.save(KEY_TOKEN, &token);
                            self.user = Some(user);
                        }
                        if forgot {
                            self.clear_password = true;
                            self.account_feedback = "New password set. You are logged in.".into();
                        } else {
                            self.account_feedback = "Password changed. Your other devices need to log in again.".into();
                        }
                    }
                }
                None
            }
            Done::Call { url, path, tag, result } => {
                if url == self.url {
                    self.called(&path, &tag, result);
                }
                None
            }
            Done::Redeem { url, result } => {
                match result {
                    Err(e) => {
                        if e.status() == 401 {
                            self.signed_out();
                        }
                        self.account_feedback = e.message();
                    }
                    Ok(u) => {
                        self.clear_redeem = true;
                        self.account_feedback = format!("You are now {}.", u.role_name().to_lowercase());
                        if url == self.url {
                            self.user = Some(u);
                        }
                    }
                }
                None
            }
            d @ (Done::Data { .. } | Done::Put { .. }) => {
                let unauthorized = match &d {
                    Done::Data { result: Err(e), .. } | Done::Put { result: Err(e), .. } => e.status() == 401,
                    _ => false,
                };
                if unauthorized {
                    self.signed_out();
                }
                Some(d)
            }
        }
    }
}

#[cfg(test)]
mod caravan_offline_tests {
    use super::*;

    fn err(status: u16) -> Error {
        Error::Server { status, code: String::new(), message: String::new(), current: None }
    }

    #[test]
    fn the_last_caravan_stays_while_the_server_is_down_and_new_data_replaces_it() {
        let mut c = Connection::new(&crate::properties::Properties::default(), "test");
        let old = crate::guild::Caravan { guild: "Old".into(), ..Default::default() };
        c.guild.caravan = Some(Ok(old));
        // down (a gateway error, or no answer): kept, marked offline
        c.caravan_done(Err(err(530)));
        assert!(matches!(&c.guild.caravan, Some(Ok(k)) if k.guild == "Old"));
        assert!(c.guild.caravan_offline);
        c.caravan_done(Err(Error::Net("refused".into())));
        assert!(matches!(&c.guild.caravan, Some(Ok(k)) if k.guild == "Old"));
        // it answers again: the new one shown
        c.caravan_done(Ok(crate::guild::Caravan { guild: "New".into(), ..Default::default() }));
        assert!(matches!(&c.guild.caravan, Some(Ok(k)) if k.guild == "New"));
        assert!(!c.guild.caravan_offline);
        // the server's own refusal (not being down): shown as such
        c.caravan_done(Err(err(403)));
        assert!(matches!(&c.guild.caravan, Some(Err(_))));
        assert!(!c.guild.caravan_offline);
    }

    #[test]
    fn an_unreachable_server_is_tried_again_every_minute() {
        let mut c = Connection::new(&crate::properties::Properties::default(), "test");
        c.connect("loot.example.com");
        c.jobs.clear();
        c.state = State::Unreachable;
        c.watch(1_000);
        assert!(c.jobs.is_empty(), "not at once");
        c.watch(1_000 + RECONNECT_MS - 1);
        assert!(c.jobs.is_empty());
        c.watch(1_000 + RECONNECT_MS);
        assert_eq!(c.state, State::Connecting);
        assert!(!c.jobs.is_empty(), "asked again");
    }
}

#[cfg(test)]
mod pending_tests {
    use super::*;

    fn waiting() -> Connection {
        let mut c = Connection { url: "https://s".into(), state: State::Online, ..Default::default() };
        let user = User { ign: "Bob".into(), status: "pending".into(), ..Default::default() };
        c.done(Done::Register { url: c.url.clone(), result: Ok((None, user)), pending_key: "lgp_k".into() });
        c
    }

    #[test]
    fn approved_logs_in_by_itself() {
        let mut c = waiting();
        assert_eq!(c.pending.as_ref().map(|p| p.ign.as_str()), Some("Bob"));
        assert!(c.props.iter().any(|(k, v)| k == KEY_PENDING && v == "https://s\tBob\tlgp_k"));
        assert_eq!(pending_of("https://s\tBob\tlgp_k"), c.pending);
        c.pending_at = 0;
        c.jobs.clear();
        c.watch(1);
        assert!(matches!(c.jobs.as_slice(), [Job::Pending { key, .. }] if key == "lgp_k"));
        c.done(Done::Pending { url: c.url.clone(), key: "lgp_k".into(), result: Ok(None) });
        assert!(c.pending.is_some() && c.user.is_none());
        let user = User { ign: "Bob".into(), status: "active".into(), ..Default::default() };
        c.done(Done::Pending { url: c.url.clone(), key: "lgp_k".into(), result: Ok(Some(("lgs_t".into(), user))) });
        assert!(c.pending.is_none() && c.token == "lgs_t" && c.user.is_some());
        assert!(c.notifications.iter().any(|n| n.key == "registration") && c.unread);
    }

    #[test]
    fn refused_tells_once() {
        let mut c = waiting();
        let refused = Error::Server { status: 410, code: "refused".into(), message: String::new(), current: None };
        c.done(Done::Pending { url: c.url.clone(), key: "lgp_k".into(), result: Err(refused) });
        assert!(c.pending.is_none() && c.user.is_none());
        assert!(c.notifications.iter().any(|n| n.title == "Registration not approved"));
    }
}
