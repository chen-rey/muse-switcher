export type WhatsNewActionKind =
  | "open_pipeline"
  | "open_groups"
  | "open_settings"
  | "open_relay"
  | "open_muse_code"
  | "open_quick_send";

export interface WhatsNewItem {
  id: string;
  badgeZh: string;
  badgeEn: string;
  badgeId?: string;
  titleZh: string;
  titleEn: string;
  titleId?: string;
  descZh: string;
  descEn: string;
  descId?: string;
  targetSelector?: string;
  fallbackSelector?: string;
  action?: WhatsNewActionKind;
  actionLabelZh?: string;
  actionLabelEn?: string;
  actionLabelId?: string;
}

export interface WhatsNewRelease {
  version: string;
  headlineZh: string;
  headlineEn: string;
  headlineId?: string;
  items: WhatsNewItem[];
}

/**
 * Append new release entries at the top whenever shipping notable user-facing features.
 * Users upgrading to a matching version see a step-by-step Spotlight Coachmark tour once.
 */
export const WHATS_NEW_RELEASES: readonly WhatsNewRelease[] = [
  {
    version: "1.9.8",
    headlineZh: "v1.9.8 新功能指引",
    headlineEn: "What's New in v1.9.8", headlineId: "Yang Baru di v1.9.8",
    items: [
      {
        id: "dedicated-updates-hub",
        badgeZh: "版本中心",
        badgeEn: "UPDATES", badgeId: "PEMBARUAN",
        titleZh: "顶栏常驻「版本与更新中心」& Star 支持入口",
        titleEn: "Dedicated Topbar Updates Hub", titleId: "Pusat Versi & Pembaruan di Topbar",
        descZh: "版本号不再藏在设置页里，左上角品牌名旁常驻版本号入口，随时查看版本动态、本版新功能与一键自动升级。",
        descEn: "Your version badge now lives right in the top-left header for instant update checks, changelogs, and one-click upgrades.",
        descId: "Lencana versi kini menetap di kiri atas header untuk cek pembaruan fork, catatan perubahan, dan yang baru — pembaruan hanya dari repo fork chen-rey, bukan upstream.",
        targetSelector: "#btn-open-update-modal",
        actionLabelZh: "看到了",
        actionLabelEn: "Got it", actionLabelId: "Paham",
      },
      {
        id: "group-media-relay-and-failclosed",
        badgeZh: "群聊稳态",
        badgeEn: "GROUPS", badgeId: "GRUP",
        titleZh: "群聊媒体自动互传 & 旁聊防串主聊终极加固",
        titleEn: "Group Media Auto-Relay & Fail-Closed Side Threads", titleId: "Relay Media Grup Otomatis & Side-Chat Fail-Closed",
        descZh: "A2A 接力与指挥官模式下，前序成员生成的图片会自动传给下一跳成员；同时加入并发冷启动错峰、顶栏真实旁聊绑定状态与 Fail-Closed 强校验，杜绝误发进主聊。",
        descEn: "Generated images now automatically relay to the next agent in A2A & Commander workflows, backed by fail-closed side-thread verification and cold-start staggering.",
        descId: "Gambar hasil generate kini otomatis diteruskan ke anggota berikutnya di alur A2A & Commander, dengan verifikasi side-chat fail-closed dan cold-start bergilir agar tidak nyasar ke chat utama.",
        targetSelector: '[data-nav="groups"]',
        action: "open_groups",
        actionLabelZh: "去群聊体验",
        actionLabelEn: "Open Groups", actionLabelId: "Buka Grup",
      },
      {
        id: "weekly-video-limit-and-scroll-guard",
        badgeZh: "体验升级",
        badgeEn: "POLISH", badgeId: "PENYEMPURNAAN",
        titleZh: "周视频限额切号、多图预压缩 & 历史阅读防抢滚动",
        titleEn: "Weekly Video Cooldown, 7 MiB Pre-Compression & Scroll Guard", titleId: "Batas Video Mingguan, Pra-Kompresi 7 MiB & Penjaga Scroll",
        descZh: "自动识别中/繁/英/韩每周视频上限并标 7 天冷却、一键切可用视频号；多图附件按 7 MiB 预算自动压缩并隔离参考图；向上翻看聊天记录时自动压制网页抢滚跳屏。",
        descEn: "Detects weekly video caps with one-click switching to video-ready accounts, compresses multi-image uploads within Muse's 8 MiB budget, and prevents scroll-jumping while reading history.",
        descId: "Mendeteksi batas video mingguan dan pindah sekali klik ke akun yang siap video, memampatkan upload banyak gambar dalam anggaran 8 MiB Muse, dan mencegah scroll melompat saat membaca riwayat.",
        targetSelector: "#btn-switch-best-quota",
        fallbackSelector: '[data-nav="accounts"]',
        actionLabelZh: "太棒了",
        actionLabelEn: "Awesome", actionLabelId: "Mantap",
      },
    ],
  },
  {
    version: "1.9.7",
    headlineZh: "v1.9.7 新功能指引",
    headlineEn: "What's New in v1.9.7", headlineId: "Yang Baru di v1.9.7",
    items: [
      {
        id: "desktop-toast-notifications",
        badgeZh: "通知",
        badgeEn: "ALERTS", badgeId: "NOTIFIKASI",
        titleZh: "Windows 原生桌面通知",
        titleEn: "Native Windows Desktop Notifications", titleId: "Notifikasi Desktop Asli Windows",
        descZh: "后台或最小化账号完成回复、等待授权时，系统通知会提醒你；前台账号不会打扰。",
        descEn: "Get a system notification when a background or minimized account finishes replying or waits for approval, without foreground interruptions.",
        descId: "Dapat notifikasi sistem saat akun di background atau diminimalkan selesai membalas atau menunggu persetujuan, tanpa mengganggu akun yang sedang dibuka.",
        targetSelector: "#set-desktop-notify",
        fallbackSelector: '[data-nav="settings"]',
        action: "open_settings",
        actionLabelZh: "去设置",
        actionLabelEn: "Open Settings", actionLabelId: "Buka Pengaturan",
      },
      {
        id: "group-poll-hardening",
        badgeZh: "群聊修复",
        badgeEn: "GROUP FIX", badgeId: "FIX GRUP",
        titleZh: "群聊轮询更稳",
        titleEn: "Steadier Group Chat Polling", titleId: "Polling Chat Grup Lebih Stabil",
        descZh: "成员先说过渡句再跑长工具时，不再被误判提前结束（#23）。",
        descEn: "Members that send a preamble before a long tool call are no longer finalized early (#23).",
        descId: "Anggota yang mengirim kalimat pembuka sebelum tool lama jalan tidak lagi dianggap selesai terlalu cepat (#23).",
        fallbackSelector: '[data-nav="groups"]',
        action: "open_groups",
        actionLabelZh: "知道了",
        actionLabelEn: "Got it", actionLabelId: "Paham",
      },
      {
        id: "upload-and-media-originals",
        badgeZh: "上传与素材",
        badgeEn: "MEDIA", badgeId: "MEDIA",
        titleZh: "图片拖拽上传修复与原图下载",
        titleEn: "Image Upload Fix & Original Media Download", titleId: "Fix Upload Gambar & Unduh Media Asli",
        descZh: "Windows 端拖拽上传图片恢复正常；MCP 可取回高清原图与原视频。",
        descEn: "Drag-and-drop image upload works again on Windows, and MCP can fetch full-resolution original images and videos.",
        descId: "Upload gambar drag-and-drop normal lagi di Windows, dan MCP bisa mengambil gambar serta video asli resolusi penuh.",
        fallbackSelector: '[data-nav="accounts"]',
        actionLabelZh: "知道了",
        actionLabelEn: "Got it", actionLabelId: "Paham",
      },
    ],
  },
  {
    version: "1.9.6",
    headlineZh: "v1.9.6 新功能指引",
    headlineEn: "What's New in v1.9.6", headlineId: "Yang Baru di v1.9.6",
    items: [
      {
        id: "quote-and-space-handoff",
        badgeZh: "单聊升级",
        badgeEn: "CHAT", badgeId: "CHAT",
        titleZh: "卡片式划词引用 & Shared Spaces 跨号接力",
        titleEn: "Visual Quote Reply & Shared Spaces Handoff", titleId: "Balas Kutip Visual & Relay Shared Spaces",
        descZh: "在单聊里划选文字即可弹出精致的卡片式「引用回复」（发送时自动带入引用上下文）；单聊顶栏新增「空间接力」，一键把官方 Shared Space 丢给另一个账号继续协作，零社交图谱关联。",
        descEn: "Select any text in Muse chat for a sleek floating Quote Card above the composer; use Space Handoff in the chat bar to open a Shared Space in another isolated account.", descId: "Pilih teks apa pun di chat Muse untuk Kartu Kutip melayang di atas composer; pakai Relay Space di bar chat untuk membuka Shared Space di akun terisolasi lain.",
        targetSelector: "#btn-handoff-space",
        fallbackSelector: '[data-nav="accounts"]',
        actionLabelZh: "知道了",
        actionLabelEn: "Got it", actionLabelId: "Paham",
      },
      {
        id: "group-telemetry-and-space",
        badgeZh: "群聊升级",
        badgeEn: "GROUPS", badgeId: "GRUP",
        titleZh: "群成员实时状态条（防假死）& 绑定共享 Space",
        titleEn: "Live Group Telemetry & Pinned Shared Space", titleId: "Telemetri Grup Live & Shared Space Terpin",
        descZh: "群聊顶部实时显示每个账号的预热/排队/干活耗时与 45 秒疑似假死预警，支持一键预热本群冷账号；顶栏支持钉选官方 Shared Space 白板供全群直达。",
        descEn: "Track every member's warm/queued/working/stalled status live at the top of group chats, one-click warm cold accounts, and pin a Shared Space to the room.", descId: "Pantau status warm/antre/bekerja/macet tiap anggota secara live di atas grup, hangatkan akun dingin sekali klik, dan pin Shared Space ke ruangan.",
        targetSelector: '[data-nav="groups"]',
        action: "open_groups",
        actionLabelZh: "去群聊看看",
        actionLabelEn: "Open Groups", actionLabelId: "Buka Grup",
      },
      {
        id: "tools-drawer-and-backup",
        badgeZh: "界面减负",
        badgeEn: "UX", badgeId: "UX",
        titleZh: "顶栏「工具」抽屉 & 左下角一键跨设备迁移",
        titleEn: "Tools Drawer & One-Click Backup/Migrate", titleId: "Laci Alat & Backup/Migrasi Sekali Klik",
        descZh: "分屏、用量统计、定时任务、迷你窗与手机互联收进右上角「工具」弹出菜单；账号侧边栏左下角直达「备份/迁移」，一键导出全部账号到另一台电脑。",
        descEn: "Secondary tools now live cleanly in the animated Tools menu, and Backup/Migrate is one click away at the bottom-left of the Accounts sidebar.", descId: "Tool sekunder kini rapi di menu Alat beranimasi, dan Backup/Migrasi sekali klik di kiri bawah sidebar Akun.",
        targetSelector: "#btn-topbar-tools-menu",
        fallbackSelector: ".sidebar-foot-link",
        actionLabelZh: "真清爽",
        actionLabelEn: "Nice", actionLabelId: "Rapi",
      },
      {
        id: "tray-auto-approve-and-mcp",
        badgeZh: "自动化升级",
        badgeEn: "AUTO", badgeId: "OTOMATIS",
        titleZh: "托盘挂机自动审批 & MCP 7 工具 / MuseLink 协同",
        titleEn: "Minimized Auto-Approve & 7 MCP Tools / MuseLink", titleId: "Auto-Approve Saat Minimize & 7 Tool MCP / MuseLink",
        descZh: "最小化或藏进托盘打游戏时也能由原生定时器驱动自动审批；本地 MCP 网关新增本地文件上传、媒体下载与容器预热，并支持 MuseLink 开源生态联动。",
        descEn: "Auto-approve now keeps firing even when minimized or hidden to tray; Local MCP Gateway adds file upload, media download & warmup alongside MuseLink synergy.", descId: "Auto-approve tetap jalan walau minimize atau sembunyi di tray; MCP Gateway lokal menambah upload file, unduh media & warmup plus sinergi MuseLink.",
        targetSelector: '[data-nav="muse_code"]',
        action: "open_muse_code",
        actionLabelZh: "前往配置",
        actionLabelEn: "Configure", actionLabelId: "Konfigurasi",
      },
    ],
  },
  {
    version: "1.9.5",
    headlineZh: "v1.9.5 新功能指引",
    headlineEn: "What's New in v1.9.5",
    items: [
      {
        id: "local-bridge-and-gateway",
        badgeZh: "重磅能力",
        badgeEn: "BRIDGE",
        titleZh: "本机电脑桥接 & 外部工具直连网关",
        titleEn: "Local Computer Bridge & Local Gateway",
        descZh: "让 Muse 在白名单目录内安全读写文件与执行指令（写入/终端强制人工审批），同时支持 Claude Code / Cursor / Codex 直连本机多号。",
        descEn: "Let Muse safely access whitelisted local folders with explicit approval prompts, and connect Claude Code / Cursor / Codex to your accounts.",
        targetSelector: '[data-nav="muse_code"]',
        action: "open_muse_code",
        actionLabelZh: "前往配置",
        actionLabelEn: "Configure",
      },
      {
        id: "desktop-quick-send-hotkey",
        badgeZh: "效率提升",
        badgeEn: "QUICK SEND",
        titleZh: "桌面快发、截屏直投 & 自定义全局热键",
        titleEn: "Desktop Quick-Send & Custom Global Hotkey",
        descZh: "后台任意界面按全局热键（默认 ⌥⇧M / Alt+Shift+M，可在设置自定义）一键唤出快发与区域截屏，秒投给指定 Muse 账号。",
        descEn: "Summon Quick-Send & region capture from anywhere with a customizable global hotkey (default ⌥⇧M / Alt+Shift+M).",
        targetSelector: "#btn-open-quick-send-subbar",
        action: "open_quick_send",
        actionLabelZh: "立即体验",
        actionLabelEn: "Try Now",
      },
      {
        id: "pipeline-gallery-and-breaker",
        badgeZh: "生产线升级",
        badgeEn: "PIPELINE",
        titleZh: "集中素材画廊 & 视频通道自适应熔断",
        titleEn: "Media Gallery & Adaptive Video Circuit-Breaker",
        descZh: "批量生成的图/视频统一收入画廊支持灯箱预览与批量下载；单号连续撞限额按 1h→6h→24h 阶梯冷却并自动换号接力。",
        descEn: "Browse & batch-download generated media in one gallery; repeated video limits auto-escalate 1h→6h→24h cooldowns and failover cleanly.",
        targetSelector: "#btn-open-pipeline-subbar",
        fallbackSelector: "#btn-open-pipeline",
        action: "open_pipeline",
        actionLabelZh: "打开生产线",
        actionLabelEn: "Open Pipeline",
      },
    ],
  },
  {
    version: "1.9.4",
    headlineZh: "v1.9.4 新功能指引",
    headlineEn: "What's New in v1.9.4",
    items: [
      {
        id: "pipeline-entry-spotlight",
        badgeZh: "新入口",
        badgeEn: "NEW",
        titleZh: "「多号生产线」就在这里",
        titleEn: "Batch Production Pipeline",
        descZh: "点这里批量导入 Prompt 错峰派发，撞视频/周限额自动标 7 天冷却并换号接力。",
        descEn: "Batch-queue prompts with staggered multi-account dispatch and automatic 7-day cooldown failover.",
        targetSelector: "#btn-open-pipeline-subbar",
        fallbackSelector: "#btn-open-pipeline",
        action: "open_pipeline",
        actionLabelZh: "打开看看",
        actionLabelEn: "Open now",
      },
      {
        id: "dedicated-group-threads",
        badgeZh: "群聊升级",
        badgeEn: "GROUPS",
        titleZh: "专属副聊天室 & 防切室污染锁",
        titleEn: "Dedicated Sub-Threads & Lock",
        descZh: "群聊自动为每位成员绑定专属副聊天室不污染主聊，并补齐繁中界面与 45 秒卡发送自恢复。",
        descEn: "Routes group prompts to dedicated per-member sub-threads with zh-TW support and 45s stall recovery.",
        targetSelector: '[data-nav="groups"]',
        action: "open_groups",
        actionLabelZh: "去群聊室",
        actionLabelEn: "Open Groups",
      },
      {
        id: "relay-media-approval",
        badgeZh: "手机互联",
        badgeEn: "RELAY",
        titleZh: "手机端支持看图/视频、发图与审批",
        titleEn: "Mobile Relay Media & Approval",
        descZh: "扫码连接后可直接查看生成图片（点击全屏）、视频首帧与链接，支持发图、允许/拒绝授权与停止生成。",
        descEn: "View generated images, video previews & links on mobile; send photos, Allow/Deny tools & stop runs.",
        targetSelector: "#btn-open-relay-modal",
        action: "open_relay",
        actionLabelZh: "扫码配对",
        actionLabelEn: "Open Relay",
      },
    ],
  },
  {
    version: "1.9.3",
    headlineZh: "v1.9.3 新功能速览",
    headlineEn: "What's New in v1.9.3",
    items: [
      {
        id: "batch-pipeline",
        badgeZh: "新功能",
        badgeEn: "NEW",
        titleZh: "多号生产线（批量队列 + 7 天视频冷却）",
        titleEn: "Batch Production Pipeline & 7-Day Video Cooldown",
        descZh: "支持批量导入 Prompt 错峰并发派发，撞视频/周限额自动标记冷却并换号接力。入口就在顶部子栏「生产线」按钮。",
        descEn: "Queue prompts with staggered multi-account dispatch, automatic cooldown & requeue on limits. Open it anytime from the topbar Pipeline button.",
        action: "open_pipeline",
        actionLabelZh: "打开生产线 →",
        actionLabelEn: "Open Pipeline →",
      },
      {
        id: "group-chat-upgrades",
        badgeZh: "群聊升级",
        badgeEn: "GROUPS",
        titleZh: "并排对比、跳过/换号补发 & 联动生产线",
        titleEn: "Compare View, Skip/Reroute & Send to Pipeline",
        descZh: "同轮多号回复可切换并排对比与一键采纳，支持单成员跳过/换号、一键提取 Prompt 送入生产线、群内搜索与脱敏导出 .md。",
        descEn: "Compare parallel replies side by side, adopt the best answer, skip/reroute stuck accounts, send prompts to Pipeline, search, and export redacted .md.",
        action: "open_groups",
        actionLabelZh: "去群聊室 →",
        actionLabelEn: "Open Groups →",
      },
      {
        id: "auto-approve-qol",
        badgeZh: "体验优化",
        badgeEn: "POLISH",
        titleZh: "自动审批 v2.1 重构 & 自定义下载目录",
        titleEn: "Auto-Approve v2.1 & Custom Download Folder",
        descZh: "自动审批改用即时 DOM 监听与完整点击链，减少漏点与误杀；设置页新增自定义下载目录与一键脱敏诊断导出。",
        descEn: "Rebuilt auto-approve with instant observer & full click dispatch, plus custom download folder and redacted diagnostics in Settings.",
        action: "open_settings",
        actionLabelZh: "查看设置 →",
        actionLabelEn: "Open Settings →",
      },
    ],
  },
];

export function normalizeVersionTag(raw: string | null | undefined): string {
  return String(raw || "").trim().replace(/^v/i, "");
}

export function getWhatsNewForVersion(version: string | null | undefined): WhatsNewRelease | null {
  const norm = normalizeVersionTag(version);
  if (!norm) return null;
  return WHATS_NEW_RELEASES.find((r) => normalizeVersionTag(r.version) === norm) ?? null;
}

export function getLatestWhatsNew(): WhatsNewRelease {
  return WHATS_NEW_RELEASES[0];
}

export function shouldAutoShowWhatsNew(
  currentVersion: string | null | undefined,
  lastSeenVersion: string | null | undefined
): boolean {
  const cur = normalizeVersionTag(currentVersion);
  if (!cur) return false;
  if (!getWhatsNewForVersion(cur)) return false;
  return normalizeVersionTag(lastSeenVersion) !== cur;
}
