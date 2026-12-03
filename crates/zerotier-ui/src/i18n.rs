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

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Zh => "zh",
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
    SandboxTerminal,
    SandboxIsolation,
    HelpTagline,
    HelpWhatTitle,
    HelpWhat,
    HelpNeedsTitle,
    HelpNeeds,
    HelpUseTitle,
    HelpUse,
    HelpAddressTitle,
    HelpNoAddress,
    HelpConsole,
    HelpScroller,
    HelpKeys,
    KeyHelp,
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
        SandboxTerminal => (
            "Bac à sable : sudo bloqué ici. Tapez dans Terminal :",
            "Sandbox: sudo is blocked here. Type in Terminal:",
            "サンドボックス内ではsudo不可。Terminalで入力:",
            "沙盒中无法使用sudo。请在Terminal输入:",
        ),
        SandboxIsolation => (
            "Ou : Réglages > Apps > ZeroTier, désactivez Isolation, puis relancez.",
            "Or: Settings > Apps > ZeroTier, turn Isolation off, then restart.",
            "または 設定 > Apps > ZeroTier で Isolation をオフにして再起動",
            "或: 设置 > Apps > ZeroTier 关闭 Isolation 后重启",
        ),
        HelpTagline => ("Vos machines sur un même réseau privé", "Your machines on one private network", "すべての端末を1つのプライベート網に", "让所有设备处于同一私有网络"),
        HelpWhatTitle => ("À quoi ça sert ?", "What is it for?", "これは何?", "有什么用?"),
        HelpWhat => ("ZeroTier crée un réseau privé chiffré\nentre vos machines, où qu'elles soient.\nSSH, fichiers, web : comme à la maison,\nsans ouvrir de port sur la box.", "ZeroTier makes an encrypted private network\nof your machines, wherever they are.\nSSH, files, web: just like at home,\nwith no port to open on your router.", "ZeroTierは離れた端末どうしを\n暗号化したプライベート網で結びます。\nSSHもファイルもWebも自宅のように。\nルーターのポート開放は不要です。", "ZeroTier 在各地的设备之间\n建立加密的私有网络。\nSSH、文件、网页,就像在家里一样,\n无需在路由器上开放端口。"),
        HelpNeedsTitle => ("Prérequis", "What you need", "必要なもの", "准备工作"),
        HelpNeeds => ("Un accès à Internet\nUn compte ZeroTier et un réseau\nLe service zerotier-one (Entrée : installer)\nGh0st OS bloque sudo : lancez dans Terminal\nsudo /usr/lib/zerotier-cardputer/zerotier-setup", "Internet access\nA ZeroTier account and a network\nThe zerotier-one service (Enter: install)\nGh0st OS blocks sudo: run in the Terminal\nsudo /usr/lib/zerotier-cardputer/zerotier-setup", "インターネット接続\nZeroTierのアカウントとネットワーク\nzerotier-oneサービス (Enterで導入)\nGh0st OSではTerminalで実行:\nsudo /usr/lib/zerotier-cardputer/zerotier-setup", "互联网连接\nZeroTier 账户和一个网络\nzerotier-one 服务 (按Enter安装)\nGh0st OS 中请在 Terminal 运行:\nsudo /usr/lib/zerotier-cardputer/zerotier-setup"),
        HelpUseTitle => ("Mode d'emploi", "How to use it", "使い方", "使用方法"),
        HelpUse => ("1. Créez un réseau sur le site\n2. N : tapez son ID (16 caractères)\n3. Sur le site, autorisez cet appareil\nEntrée : connecter    D : déconnecter\nL : quitter    R : actualiser", "1. Create a network on the web site\n2. N: type its ID (16 characters)\n3. On the site, authorise this device\nEnter: connect    D: disconnect\nL: leave    R: refresh", "1. Webサイトでネットワークを作成\n2. N: ネットワークID(16文字)を入力\n3. サイトでこの端末を承認\nEnter: 接続    D: 切断\nL: 退出    R: 更新", "1. 在网站上创建网络\n2. 按 N 输入网络ID (16位)\n3. 在网站上授权本设备\nEnter: 连接    D: 断开\nL: 退出    R: 刷新"),
        HelpAddressTitle => ("Adresse ZeroTier de cet appareil", "ZeroTier address of this device", "この端末のZeroTierアドレス", "本设备的 ZeroTier 地址"),
        HelpNoAddress => ("service indisponible pour l'instant", "service not available yet", "サービスはまだ使えません", "服务暂不可用"),
        HelpConsole => ("Réseaux et autorisations :", "Networks and authorisations:", "ネットワーク管理と承認:", "网络管理与授权:"),
        HelpScroller => ("ZeroStack présente ZeroTier pour le CardputerZero ... un réseau privé dans la poche ... salutations à tous les bidouilleurs !", "ZeroStack presents ZeroTier for the CardputerZero ... a private network in your pocket ... greetings to all tinkerers!", "ZeroStackがお届けする CardputerZero版 ZeroTier ... ポケットの中のプライベート網 ...", "ZeroStack 为 CardputerZero 呈现 ZeroTier ... 口袋里的私有网络 ..."),
        HelpKeys => ("Gauche/Droite (Z/C) : scène    M : son    Esc : retour", "Left/Right (Z/C): scene    M: sound    Esc: back", "左右(Z/C): 場面    M: 音    Esc: 戻る", "左右(Z/C): 场景    M: 声音    Esc: 返回"),
        KeyHelp => ("aide", "help", "ヘルプ", "帮助"),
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
