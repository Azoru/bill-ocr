//! Khai báo tên icon có kiểu và cách ánh xạ mỗi tên/style sang đường dẫn SVG. Crate liên quan: `app_assets`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use gpui_kit::{SharedString, component::IconNamed};

/// A Heroicons SVG style.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IconVariant {
    Outline,
    Solid,
    Mini,
    Micro,
}

// Khối `impl` liên kết hành vi của `IconVariant` với các trait hoặc method được khai báo bên trong.
impl IconVariant {
    // Hàm `directory` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `directory` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn directory(self) -> &'static str {
        match self {
            Self::Outline => "outline",
            Self::Solid => "solid",
            Self::Mini => "mini",
            Self::Micro => "micro",
        }
    }
}

macro_rules! heroicons {
    ($($name:ident => $file:literal,)+) => {
        /// A named icon from the embedded Heroicons catalog.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum IconName { $($name,)+ }

        // Khối `impl` liên kết hành vi của `IconName` với các trait hoặc method được khai báo bên trong.
        impl IconName {
            /// Every icon in the catalog.
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            // Hàm `file_name` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            // Usage: gọi `file_name` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            fn file_name(self) -> &'static str {
                match self { $(Self::$name => $file,)+ }
            }

            /// Select the icon style.
            pub fn variant(self, variant: IconVariant) -> AppIcon {
                AppIcon { name: self, variant }
            }

            /// Select the solid style.
            pub fn outline(self) -> AppIcon { self.variant(IconVariant::Outline) }
            /// Hàm `solid` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            /// Usage: gọi `solid` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            pub fn solid(self) -> AppIcon { self.variant(IconVariant::Solid) }
            /// Hàm `mini` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            /// Usage: gọi `mini` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            pub fn mini(self) -> AppIcon { self.variant(IconVariant::Mini) }
            /// Hàm `micro` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            /// Usage: gọi `micro` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            pub fn micro(self) -> AppIcon { self.variant(IconVariant::Micro) }
        }
    };
}

heroicons! {
    AcademicCap => "academic-cap",
    AdjustmentsHorizontal => "adjustments-horizontal",
    AdjustmentsVertical => "adjustments-vertical",
    ArchiveBoxArrowDown => "archive-box-arrow-down",
    ArchiveBoxXMark => "archive-box-x-mark",
    ArchiveBox => "archive-box",
    ArrowDownCircle => "arrow-down-circle",
    ArrowDownLeft => "arrow-down-left",
    ArrowDownOnSquareStack => "arrow-down-on-square-stack",
    ArrowDownOnSquare => "arrow-down-on-square",
    ArrowDownRight => "arrow-down-right",
    ArrowDownTray => "arrow-down-tray",
    ArrowDown => "arrow-down",
    ArrowLeftCircle => "arrow-left-circle",
    ArrowLeftEndOnRectangle => "arrow-left-end-on-rectangle",
    ArrowLeftStartOnRectangle => "arrow-left-start-on-rectangle",
    ArrowLeft => "arrow-left",
    ArrowLongDown => "arrow-long-down",
    ArrowLongLeft => "arrow-long-left",
    ArrowLongRight => "arrow-long-right",
    ArrowLongUp => "arrow-long-up",
    ArrowPathRoundedSquare => "arrow-path-rounded-square",
    ArrowPath => "arrow-path",
    ArrowRightCircle => "arrow-right-circle",
    ArrowRightEndOnRectangle => "arrow-right-end-on-rectangle",
    ArrowRightStartOnRectangle => "arrow-right-start-on-rectangle",
    ArrowRight => "arrow-right",
    ArrowTopRightOnSquare => "arrow-top-right-on-square",
    ArrowTrendingDown => "arrow-trending-down",
    ArrowTrendingUp => "arrow-trending-up",
    ArrowTurnDownLeft => "arrow-turn-down-left",
    ArrowTurnDownRight => "arrow-turn-down-right",
    ArrowTurnLeftDown => "arrow-turn-left-down",
    ArrowTurnLeftUp => "arrow-turn-left-up",
    ArrowTurnRightDown => "arrow-turn-right-down",
    ArrowTurnRightUp => "arrow-turn-right-up",
    ArrowTurnUpLeft => "arrow-turn-up-left",
    ArrowTurnUpRight => "arrow-turn-up-right",
    ArrowUpCircle => "arrow-up-circle",
    ArrowUpLeft => "arrow-up-left",
    ArrowUpOnSquareStack => "arrow-up-on-square-stack",
    ArrowUpOnSquare => "arrow-up-on-square",
    ArrowUpRight => "arrow-up-right",
    ArrowUpTray => "arrow-up-tray",
    ArrowUp => "arrow-up",
    ArrowUturnDown => "arrow-uturn-down",
    ArrowUturnLeft => "arrow-uturn-left",
    ArrowUturnRight => "arrow-uturn-right",
    ArrowUturnUp => "arrow-uturn-up",
    ArrowsPointingIn => "arrows-pointing-in",
    ArrowsPointingOut => "arrows-pointing-out",
    ArrowsRightLeft => "arrows-right-left",
    ArrowsUpDown => "arrows-up-down",
    AtSymbol => "at-symbol",
    Backspace => "backspace",
    Backward => "backward",
    Banknotes => "banknotes",
    Bars2 => "bars-2",
    Bars3BottomLeft => "bars-3-bottom-left",
    Bars3BottomRight => "bars-3-bottom-right",
    Bars3CenterLeft => "bars-3-center-left",
    Bars3 => "bars-3",
    Bars4 => "bars-4",
    BarsArrowDown => "bars-arrow-down",
    BarsArrowUp => "bars-arrow-up",
    Battery0 => "battery-0",
    Battery100 => "battery-100",
    Battery50 => "battery-50",
    Beaker => "beaker",
    BellAlert => "bell-alert",
    BellSlash => "bell-slash",
    BellSnooze => "bell-snooze",
    Bell => "bell",
    Bold => "bold",
    BoltSlash => "bolt-slash",
    Bolt => "bolt",
    BookOpen => "book-open",
    BookmarkSlash => "bookmark-slash",
    BookmarkSquare => "bookmark-square",
    Bookmark => "bookmark",
    Briefcase => "briefcase",
    BugAnt => "bug-ant",
    BuildingLibrary => "building-library",
    BuildingOffice2 => "building-office-2",
    BuildingOffice => "building-office",
    BuildingStorefront => "building-storefront",
    Cake => "cake",
    Calculator => "calculator",
    CalendarDateRange => "calendar-date-range",
    CalendarDays => "calendar-days",
    Calendar => "calendar",
    Camera => "camera",
    ChartBarSquare => "chart-bar-square",
    ChartBar => "chart-bar",
    ChartPie => "chart-pie",
    ChatBubbleBottomCenterText => "chat-bubble-bottom-center-text",
    ChatBubbleBottomCenter => "chat-bubble-bottom-center",
    ChatBubbleLeftEllipsis => "chat-bubble-left-ellipsis",
    ChatBubbleLeftRight => "chat-bubble-left-right",
    ChatBubbleLeft => "chat-bubble-left",
    ChatBubbleOvalLeftEllipsis => "chat-bubble-oval-left-ellipsis",
    ChatBubbleOvalLeft => "chat-bubble-oval-left",
    CheckBadge => "check-badge",
    CheckCircle => "check-circle",
    Check => "check",
    ChevronDoubleDown => "chevron-double-down",
    ChevronDoubleLeft => "chevron-double-left",
    ChevronDoubleRight => "chevron-double-right",
    ChevronDoubleUp => "chevron-double-up",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUpDown => "chevron-up-down",
    ChevronUp => "chevron-up",
    CircleStack => "circle-stack",
    ClipboardDocumentCheck => "clipboard-document-check",
    ClipboardDocumentList => "clipboard-document-list",
    ClipboardDocument => "clipboard-document",
    Clipboard => "clipboard",
    Clock => "clock",
    CloudArrowDown => "cloud-arrow-down",
    CloudArrowUp => "cloud-arrow-up",
    Cloud => "cloud",
    CodeBracketSquare => "code-bracket-square",
    CodeBracket => "code-bracket",
    Cog6Tooth => "cog-6-tooth",
    Cog8Tooth => "cog-8-tooth",
    Cog => "cog",
    CommandLine => "command-line",
    ComputerDesktop => "computer-desktop",
    CpuChip => "cpu-chip",
    CreditCard => "credit-card",
    CubeTransparent => "cube-transparent",
    Cube => "cube",
    CurrencyBangladeshi => "currency-bangladeshi",
    CurrencyDollar => "currency-dollar",
    CurrencyEuro => "currency-euro",
    CurrencyPound => "currency-pound",
    CurrencyRupee => "currency-rupee",
    CurrencyYen => "currency-yen",
    CursorArrowRays => "cursor-arrow-rays",
    CursorArrowRipple => "cursor-arrow-ripple",
    DevicePhoneMobile => "device-phone-mobile",
    DeviceTablet => "device-tablet",
    Divide => "divide",
    DocumentArrowDown => "document-arrow-down",
    DocumentArrowUp => "document-arrow-up",
    DocumentChartBar => "document-chart-bar",
    DocumentCheck => "document-check",
    DocumentCurrencyBangladeshi => "document-currency-bangladeshi",
    DocumentCurrencyDollar => "document-currency-dollar",
    DocumentCurrencyEuro => "document-currency-euro",
    DocumentCurrencyPound => "document-currency-pound",
    DocumentCurrencyRupee => "document-currency-rupee",
    DocumentCurrencyYen => "document-currency-yen",
    DocumentDuplicate => "document-duplicate",
    DocumentMagnifyingGlass => "document-magnifying-glass",
    DocumentMinus => "document-minus",
    DocumentPlus => "document-plus",
    DocumentText => "document-text",
    Document => "document",
    EllipsisHorizontalCircle => "ellipsis-horizontal-circle",
    EllipsisHorizontal => "ellipsis-horizontal",
    EllipsisVertical => "ellipsis-vertical",
    EnvelopeOpen => "envelope-open",
    Envelope => "envelope",
    Equals => "equals",
    ExclamationCircle => "exclamation-circle",
    ExclamationTriangle => "exclamation-triangle",
    EyeDropper => "eye-dropper",
    EyeSlash => "eye-slash",
    Eye => "eye",
    FaceFrown => "face-frown",
    FaceSmile => "face-smile",
    Film => "film",
    FingerPrint => "finger-print",
    Fire => "fire",
    Flag => "flag",
    FolderArrowDown => "folder-arrow-down",
    FolderMinus => "folder-minus",
    FolderOpen => "folder-open",
    FolderPlus => "folder-plus",
    Folder => "folder",
    Forward => "forward",
    Funnel => "funnel",
    Gif => "gif",
    GiftTop => "gift-top",
    Gift => "gift",
    GlobeAlt => "globe-alt",
    GlobeAmericas => "globe-americas",
    GlobeAsiaAustralia => "globe-asia-australia",
    GlobeEuropeAfrica => "globe-europe-africa",
    H1 => "h1",
    H2 => "h2",
    H3 => "h3",
    HandRaised => "hand-raised",
    HandThumbDown => "hand-thumb-down",
    HandThumbUp => "hand-thumb-up",
    Hashtag => "hashtag",
    Heart => "heart",
    HomeModern => "home-modern",
    Home => "home",
    Identification => "identification",
    InboxArrowDown => "inbox-arrow-down",
    InboxStack => "inbox-stack",
    Inbox => "inbox",
    InformationCircle => "information-circle",
    Italic => "italic",
    Key => "key",
    Language => "language",
    Lifebuoy => "lifebuoy",
    LightBulb => "light-bulb",
    LinkSlash => "link-slash",
    Link => "link",
    ListBullet => "list-bullet",
    LockClosed => "lock-closed",
    LockOpen => "lock-open",
    MagnifyingGlassCircle => "magnifying-glass-circle",
    MagnifyingGlassMinus => "magnifying-glass-minus",
    MagnifyingGlassPlus => "magnifying-glass-plus",
    MagnifyingGlass => "magnifying-glass",
    MapPin => "map-pin",
    Map => "map",
    Megaphone => "megaphone",
    Microphone => "microphone",
    MinusCircle => "minus-circle",
    Minus => "minus",
    Moon => "moon",
    MusicalNote => "musical-note",
    Newspaper => "newspaper",
    NoSymbol => "no-symbol",
    NumberedList => "numbered-list",
    PaintBrush => "paint-brush",
    PaperAirplane => "paper-airplane",
    PaperClip => "paper-clip",
    PauseCircle => "pause-circle",
    Pause => "pause",
    PencilSquare => "pencil-square",
    Pencil => "pencil",
    PercentBadge => "percent-badge",
    PhoneArrowDownLeft => "phone-arrow-down-left",
    PhoneArrowUpRight => "phone-arrow-up-right",
    PhoneXMark => "phone-x-mark",
    Phone => "phone",
    Photo => "photo",
    PlayCircle => "play-circle",
    PlayPause => "play-pause",
    Play => "play",
    PlusCircle => "plus-circle",
    Plus => "plus",
    Power => "power",
    PresentationChartBar => "presentation-chart-bar",
    PresentationChartLine => "presentation-chart-line",
    Printer => "printer",
    PuzzlePiece => "puzzle-piece",
    QrCode => "qr-code",
    QuestionMarkCircle => "question-mark-circle",
    QueueList => "queue-list",
    Radio => "radio",
    ReceiptPercent => "receipt-percent",
    ReceiptRefund => "receipt-refund",
    RectangleGroup => "rectangle-group",
    RectangleStack => "rectangle-stack",
    RocketLaunch => "rocket-launch",
    Rss => "rss",
    Scale => "scale",
    Scissors => "scissors",
    ServerStack => "server-stack",
    Server => "server",
    Share => "share",
    ShieldCheck => "shield-check",
    ShieldExclamation => "shield-exclamation",
    ShoppingBag => "shopping-bag",
    ShoppingCart => "shopping-cart",
    SignalSlash => "signal-slash",
    Signal => "signal",
    Slash => "slash",
    Sparkles => "sparkles",
    SpeakerWave => "speaker-wave",
    SpeakerXMark => "speaker-x-mark",
    Square2Stack => "square-2-stack",
    Square3Stack3d => "square-3-stack-3d",
    Squares2x2 => "squares-2x2",
    SquaresPlus => "squares-plus",
    Star => "star",
    StopCircle => "stop-circle",
    Stop => "stop",
    Strikethrough => "strikethrough",
    Sun => "sun",
    Swatch => "swatch",
    TableCells => "table-cells",
    Tag => "tag",
    Ticket => "ticket",
    Trash => "trash",
    Trophy => "trophy",
    Truck => "truck",
    Tv => "tv",
    Underline => "underline",
    UserCircle => "user-circle",
    UserGroup => "user-group",
    UserMinus => "user-minus",
    UserPlus => "user-plus",
    User => "user",
    Users => "users",
    Variable => "variable",
    VideoCameraSlash => "video-camera-slash",
    VideoCamera => "video-camera",
    ViewColumns => "view-columns",
    ViewfinderCircle => "viewfinder-circle",
    Wallet => "wallet",
    Wifi => "wifi",
    Window => "window",
    WrenchScrewdriver => "wrench-screwdriver",
    Wrench => "wrench",
    XCircle => "x-circle",
    XMark => "x-mark",

}

/// A Heroicons name and style that can be passed to GPUI Kit icons.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppIcon {
    name: IconName,
    variant: IconVariant,
}

// Khối `impl` liên kết hành vi của `AppIcon` với các trait hoặc method được khai báo bên trong.
impl IconNamed for AppIcon {
    // Hàm `path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn path(self) -> SharedString {
        format!(
            "icons/{}/{}.svg",
            self.variant.directory(),
            self.name.file_name()
        )
        .into()
    }
}

/// The application brand logo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppLogo;

impl AppLogo {
    /// Creates the application brand logo.
    pub const fn brand() -> Self {
        Self
    }
}

impl IconNamed for AppLogo {
    fn path(self) -> SharedString {
        "icons/logo/brand.svg".into()
    }
}
