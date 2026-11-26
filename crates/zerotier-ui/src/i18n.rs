// SPDX-License-Identifier: MIT
//! French, English, Japanese and Simplified Chinese strings.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Fr,
    En,
    Ja,
    Zh,
}

impl Lang {
    /// From a locale such as `fr_FR.UTF-8` or `zh_CN`; anything unknown gives French.
    pub fn from_code(code: &str) -> Lang {
        let c = code.to_lowercase();
        if c.starts_with("en") {
            Lang::En
        } else if c.starts_with("ja") {
            Lang::Ja
        } else if c.starts_with("zh") {
            Lang::Zh
        } else {
            Lang::Fr
        }
    }

    pub fn next(self) -> Lang {
        match self {
            Lang::Fr => Lang::En,
            Lang::En => Lang::Ja,
            Lang::Ja => Lang::Zh,
            Lang::Zh => Lang::Fr,
        }
    }

    /// Face of the Noto Sans CJK collection (Han glyphs differ: Japanese = 0, Simplified Chinese = 2).
    pub fn cjk_face(self) -> u32 {
        if self == Lang::Zh { 2 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Str {
    Online,
    Offline,
    NoNetworks,
    NoNetworksHint,
    NotInstalled,
    NotInstalledHint,
    NoToken,
    NoTokenHint,
    Unreachable,
    UnreachableHint,
    Denied,
    DeniedHint,
    JoinTitle,
    JoinHint,
    DisconnectAsk,
    LeaveAsk,
    KeyConnect,
    KeyDisconnect,
    KeyJoin,
    KeyLeave,
    KeyRefresh,
    KeyOk,
    KeyCancel,
    KeyConfirm,
    Connected,
    Disconnected,
    Joined,
    Left,
    BadId,
    NoIp,
    Unnamed,
    SetupTitle,
    SetupInstallText,
    SetupAuthText,
    Password,
    SetupBusy,
    BadPassword,
    SetupDone,
    KeySetup,
    KeyExit,
}

pub fn tr(lang: Lang, s: Str) -> &'static str {
    use Str::*;
    let (fr, en, ja, zh) = match s {
        Online => ("EN LIGNE", "ONLINE", "オンライン", "在线"),
        Offline => ("HORS LIGNE", "OFFLINE", "オフライン", "离线"),
        NoNetworks => ("Aucun réseau", "No network", "ネットワークなし", "没有网络"),
        NoNetworksHint => (
            "N : rejoindre un réseau (ID à 16 chiffres)",
            "N: join a network (16-digit ID)",
            "N: ネットワークに参加(16桁のID)",
            "N: 加入网络(16位ID)",
        ),
        NotInstalled => ("ZeroTier n'est pas installé", "ZeroTier is not installed", "ZeroTierがインストールされていません", "未安装ZeroTier"),
        NotInstalledHint => (
            "Entrée : l'installer (Internet requis)",
            "Enter: install it (Internet required)",
            "Enter: インストール(ネット接続が必要)",
            "按Enter: 安装(需要联网)",
        ),
        NoToken => ("Jeton ZeroTier introuvable", "ZeroTier token not found", "ZeroTierのトークンがありません", "找不到ZeroTier令牌"),
        NoTokenHint => (
            "Entrée : copier le jeton et démarrer le service",
            "Enter: copy the token and start the service",
            "Enter: トークンをコピーしてサービスを起動",
            "按Enter: 复制令牌并启动服务",
        ),
        Unreachable => ("zerotier-one ne répond pas", "zerotier-one is not answering", "zerotier-oneが応答しません", "zerotier-one没有响应"),
        UnreachableHint => (
            "Entrée : démarrer le service",
            "Enter: start the service",
            "Enter: サービスを起動",
            "按Enter: 启动服务",
        ),
        Denied => ("Jeton refusé", "Token refused", "トークンが拒否されました", "令牌被拒绝"),
        DeniedHint => (
            "Entrée : renouveler le jeton",
            "Enter: renew the token",
            "Enter: トークンを更新",
            "按Enter: 更新令牌",
        ),
        JoinTitle => ("Rejoindre un réseau", "Join a network", "ネットワークに参加", "加入网络"),
        JoinHint => ("ID du réseau (0-9, A-F)", "Network ID (0-9, A-F)", "ネットワークID (0-9, A-F)", "网络ID (0-9, A-F)"),
        DisconnectAsk => ("Déconnecter ce réseau ?", "Disconnect this network?", "このネットワークを切断しますか?", "断开此网络?"),
        LeaveAsk => (
            "Quitter définitivement ce réseau ?",
            "Leave this network for good?",
            "このネットワークから退出しますか?",
            "彻底退出此网络?",
        ),
        KeyConnect => ("connecter", "connect", "接続", "连接"),
        KeyDisconnect => ("déco", "disc.", "切断", "断开"),
        KeyJoin => ("rejoindre", "join", "参加", "加入"),
        KeyLeave => ("quitter", "leave", "退出", "退出"),
        KeyRefresh => ("actualiser", "refresh", "更新", "刷新"),
        KeyOk => ("valider", "ok", "決定", "确定"),
        KeyCancel => ("annuler", "cancel", "戻る", "取消"),
        KeyConfirm => ("oui", "yes", "はい", "是"),
        Connected => ("Connecté", "Connected", "接続しました", "已连接"),
        Disconnected => ("Déconnecté", "Disconnected", "切断しました", "已断开"),
        Joined => ("Réseau rejoint", "Network joined", "参加しました", "已加入"),
        Left => ("Réseau quitté", "Network left", "退出しました", "已退出"),
        BadId => ("ID invalide (16 chiffres hexa)", "Invalid ID (16 hex digits)", "IDが無効です(16桁の16進数)", "ID无效(16位十六进制)"),
        NoIp => ("pas d'IP", "no IP", "IPなし", "无IP"),
        SetupTitle => ("Configurer ZeroTier", "Set up ZeroTier", "ZeroTierの設定", "设置ZeroTier"),
        SetupInstallText => (
            "ZeroTier n'est pas installé. L'installer depuis le dépôt officiel download.zerotier.com, puis démarrer le service ?",
            "ZeroTier is not installed. Install it from the official repository download.zerotier.com and start the service?",
            "ZeroTierが未インストールです。公式リポジトリ download.zerotier.com からインストールし、サービスを起動しますか?",
            "未安装ZeroTier。从官方仓库 download.zerotier.com 安装并启动服务?",
        ),
        SetupAuthText => (
            "Autoriser l'application à utiliser le service ZeroTier : démarrage du service et copie du jeton dans votre dossier.",
            "Let the app use the ZeroTier service: starts the service and copies its token to your home folder.",
            "ZeroTierサービスの利用を許可: サービスを起動し、トークンをホームにコピーします。",
            "允许应用使用ZeroTier服务: 启动服务并把令牌复制到您的主目录。",
        ),
        Password => ("Mot de passe sudo (Entrée si aucun)", "sudo password (Enter if none)", "sudoパスワード(無ければEnter)", "sudo密码(没有则直接按Enter)"),
        SetupBusy => ("En cours, patientez (jusqu'à une minute)", "Working, please wait (up to a minute)", "実行中です。しばらくお待ちください", "进行中,请稍候(最多一分钟)"),
        BadPassword => ("Mot de passe refusé", "Password refused", "パスワードが拒否されました", "密码被拒绝"),
        SetupDone => ("ZeroTier est prêt", "ZeroTier is ready", "ZeroTierの準備ができました", "ZeroTier已就绪"),
        KeySetup => ("configurer", "set up", "設定", "设置"),
        KeyExit => ("sortie", "exit", "終了", "退出"),
        Unnamed => ("(sans nom)", "(unnamed)", "(名前なし)", "(未命名)"),
    };
    match lang {
        Lang::Fr => fr,
        Lang::En => en,
        Lang::Ja => ja,
        Lang::Zh => zh,
    }
}
