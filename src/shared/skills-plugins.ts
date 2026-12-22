import type {
  PluginRecord,
  PluginSlashCommand,
  PluginWebhookAction,
  SkillRecord,
  SkillScope,
} from "./types";

function shortRandHex(len = 6): string {
  return Math.random().toString(16).slice(2, 2 + len).padEnd(len, "0");
}

export function slugifySkillName(name: string): string {
  const cleaned = name
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9\u4e00-\u9fa5_-]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return cleaned.slice(0, 32) || "skill";
}

export const BUILTIN_SKILL_PRESETS: Array<{
  id: string;
  name: string;
  slug: string;
  description: string;
  category: string;
  scope: SkillScope;
  content: string;
}> = [
  {
    id: "preset-concise-zh",
    name: "Ringkas Bahasa Indonesia",
    slug: "concise",
    description: "Jawaban langsung ke kesimpulan dan poin kunci, tanpa basa-basi.",
    category: "Umum",
    scope: "global",
    content: "Jawab dalam Bahasa Indonesia; langsung kesimpulan, dasar kunci, dan langkah yang bisa dikerjakan, tanpa basa-basi.",
  },
  {
    id: "preset-arch-review",
    name: "Review Arsitektur & Risiko",
    slug: "arch-review",
    description: "Nilai dari stabilitas, kasus tepi, keamanan, dan performa.",
    category: "Teknik",
    scope: "global",
    content:
      "Saat menganalisis solusi teknis, periksa dulu kasus tepi, race condition, keamanan izin, dan pemakaian resource; sebutkan trade-off, risiko, dan perbaikan yang realistis.",
  },
  {
    id: "preset-fact-check",
    name: "Cek Fakta Silang",
    slug: "fact-check",
    description: "Tunjuk dulu celah di pernyataan/asumsi sebelumnya, baru tambah kesimpulan.",
    category: "Review",
    scope: "group_chat",
    content:
      "Jika konteks bersama atau ucapan anggota sebelumnya ada kesalahan fakta, kontradiksi, asumsi lemah, atau yang terlewat, tunjuk dan betulkan satu-satu dulu, baru beri penilaian tambahan.",
  },
  {
    id: "preset-deep-research",
    name: "Laporan Riset Mendalam",
    slug: "research",
    description: "Output terstruktur: latar, tabel perbandingan, kesimpulan inti, sumber.",
    category: "Riset",
    scope: "global",
    content:
      "Jawab dengan format laporan riset terstruktur: 1) ringkasan kesimpulan inti (maksimal 3); 2) tabel perbandingan dimensi kunci; 3) risiko dan titik buta; 4) rekomendasi langkah berikutnya.",
  },
  {
    id: "preset-code-refactor",
    name: "Ahli Refactor Kode",
    slug: "refactor",
    description: "Fokus keterbacaan, modularitas, keamanan tipe, perubahan minimal.",
    category: "Teknik",
    scope: "muse_chat",
    content:
      "Review/refactor kode dengan perubahan minimal: utamakan bug tersembunyi, celah kasus tepi, logika duplikat; jaga kompatibilitas antarmuka; sertakan penjelasan perubahan kunci dan saran tes.",
  },
];

export function createDefaultBuiltinPlugins(nowMs = Date.now()): PluginRecord[] {
  return [
    {
      id: "builtin-auto-approve",
      name: "Auto-Approve Izin Tool",
      version: "1.0.0",
      description:
        "Mengenali popup izin tool/perintah sekali pakai di halaman Muse dan mengklik Izinkan; aksi berbahaya seperti hapus, logout, pembayaran, ganti password selalu diblokir.",
      author: "Muse Switcher",
      builtin: true,
      enabled: false,
      category: "automation",
      config: {
        preferSingleAllow: true,
        allowAllPermissions: false,
        cooldownMs: 4000,
        extraDangerKeywords: "",
      },
      updatedAtMs: nowMs,
    },
    {
      id: "builtin-quick-skill-palette",
      name: "Perintah Cepat Skill di Halaman (/slash)",
      version: "1.0.0",
      description:
        "Ketik / di kotak chat Muse untuk autocomplete Skill global dan perintah plugin, kembangkan template skill sekali klik, plus injeksi cepat kanan atas.",
      author: "Muse Switcher",
      builtin: true,
      enabled: true,
      category: "prompt",
      config: {
        triggerPrefix: "/",
        showFloatingHint: true,
      },
      slashCommands: [
        {
          command: "summary",
          title: "Ringkasan Poin",
          description: "Ringkas isi saat ini jadi 3–5 kesimpulan inti",
          template: "Ringkas isi berikut jadi 3–5 kesimpulan inti dan daftar tugas:\n\n{{input}}",
        },
        {
          command: "translate",
          title: "Terjemahan Natural",
          description: "Deteksi bahasa otomatis, beri terjemahan natural dan lancar",
          template: "Terjemahkan isi berikut secara natural (ke Bahasa Indonesia, kecuali teks Indonesia diterjemahkan ke Inggris), jaga ketepatan istilah:\n\n{{input}}",
        },
      ],
      updatedAtMs: nowMs,
    },
    {
      id: "builtin-conversation-exporter",
      name: "Ekspor Chat Muse ke Markdown",
      version: "1.0.0",
      description: "Ambil seluruh riwayat pesan sesi Muse saat ini sekali klik, ekspor jadi Markdown terstruktur atau salin ke clipboard.",
      author: "Muse Switcher",
      builtin: true,
      enabled: true,
      category: "automation",
      config: {
        includeTimestamp: true,
        includeUrlHeader: true,
      },
      updatedAtMs: nowMs,
    },
    {
      id: "builtin-custom-theme-css",
      name: "Peningkatan Layout & Gaya Halaman Muse",
      version: "1.0.0",
      description: "Injeksi CSS kustom aman ke halaman Muse (chat lebar, tipografi ringkas, sembunyikan banner berlebih).",
      author: "Muse Switcher",
      builtin: true,
      enabled: false,
      category: "ui",
      config: {
        wideChat: true,
        maxWidthPx: 1080,
      },
      customCss:
        "/* Baca lebar Muse */\nmain [class*='max-w-'] { max-width: 1080px !important; }",
      updatedAtMs: nowMs,
    },
    {
      id: "builtin-quota-keepalive",
      name: "Keep-Alive Latar & Cek Kuota Otomatis",
      version: "1.0.0",
      description: "Cek berkala validitas sesi dan kuota langganan/ekstra akun Muse yang login; dukung isolasi proxy yang sama anti-rate-limit.",
      author: "Muse Switcher",
      builtin: true,
      enabled: true,
      category: "automation",
      config: {
        intervalMins: 15,
        isolateSameProxy: true,
      },
      updatedAtMs: nowMs,
    },
  ];
}

export function ensureBuiltinPlugins(existing: PluginRecord[]): PluginRecord[] {
  const defaults = createDefaultBuiltinPlugins();
  const byId = new Map(existing.map((p) => [p.id, p]));
  const result: PluginRecord[] = [];
  for (const def of defaults) {
    const prev = byId.get(def.id);
    if (prev) {
      result.push({
        ...def,
        ...prev,
        builtin: true,
        config: { ...def.config, ...(prev.config || {}) },
      });
      byId.delete(def.id);
    } else {
      result.push(def);
    }
  }
  for (const custom of byId.values()) {
    if (!custom.builtin) {
      result.push(custom);
    }
  }
  return result;
}

/**
 * Parses a standard SKILL.md document with optional YAML frontmatter:
 * ---
 * name: Code Review
 * description: Review PRs carefully
 * slug: code-review
 * category: Teknik
 * scope: global
 * ---
 * # Instructions ...
 */
export function parseSkillMarkdown(
  raw: string,
  fallbackName = "Skill Tanpa Nama",
  sourcePath: string | null = null
): Omit<SkillRecord, "id" | "updatedAtMs"> {
  const text = raw.replace(/^\uFEFF/, "").trim();
  if (!text) {
    throw new Error("Isi SKILL.md kosong");
  }

  let frontmatter: Record<string, string> = {};
  let body = text;

  const fmMatch = text.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/);
  if (fmMatch) {
    const yamlBlock = fmMatch[1];
    body = fmMatch[2].trim();
    for (const line of yamlBlock.split(/\r?\n/)) {
      const m = line.match(/^\s*([a-zA-Z0-9_-]+)\s*:\s*(.*)$/);
      if (!m) continue;
      const key = m[1].toLowerCase();
      let val = m[2].trim();
      if (
        (val.startsWith('"') && val.endsWith('"')) ||
        (val.startsWith("'") && val.endsWith("'"))
      ) {
        val = val.slice(1, -1);
      }
      frontmatter[key] = val;
    }
  }

  let name = (frontmatter.name || "").trim();
  if (!name) {
    const h1 = body.match(/^#\s+(.+)$/m);
    name = h1 ? h1[1].trim() : fallbackName;
  }
  name = name.slice(0, 48);

  const description = (frontmatter.description || "").trim().slice(0, 160);
  const category = (frontmatter.category || "Kustom").trim().slice(0, 24);
  const rawScope = (frontmatter.scope || "global").trim().toLowerCase();
  const scope: SkillScope =
    rawScope === "muse_chat" || rawScope === "group_chat" ? rawScope : "global";
  const slug = slugifySkillName(frontmatter.slug || name);
  const content = body.slice(0, 6000);
  if (!content) {
    throw new Error(`Skill "${name}" tidak punya isi instruksi`);
  }

  return {
    name,
    slug,
    description,
    category,
    content,
    enabled: frontmatter.enabled !== "false",
    scope,
    sourcePath,
    pluginId: null,
  };
}

export function serializeSkillMarkdown(skill: Pick<SkillRecord, "name" | "slug" | "description" | "category" | "scope" | "enabled" | "content">): string {
  const esc = (s: string) => s.replace(/\r?\n/g, " ").replace(/"/g, '\\"');
  return [
    "---",
    `name: "${esc(skill.name)}"`,
    `slug: "${esc(skill.slug)}"`,
    `description: "${esc(skill.description)}"`,
    `category: "${esc(skill.category)}"`,
    `scope: "${skill.scope}"`,
    `enabled: ${skill.enabled ? "true" : "false"}`,
    "---",
    "",
    skill.content.trim(),
    "",
  ].join("\n");
}

export function renderMacroTemplate(
  template: string,
  vars: {
    input?: string;
    selection?: string;
    url?: string;
    account?: string;
    date?: string;
  }
): string {
  const nowDate = vars.date || new Date().toISOString().slice(0, 10);
  return template
    .replace(/\{\{\s*input\s*\}\}/gi, vars.input ?? "")
    .replace(/\{\{\s*selection\s*\}\}/gi, vars.selection ?? "")
    .replace(/\{\{\s*url\s*\}\}/gi, vars.url ?? "")
    .replace(/\{\{\s*account\s*\}\}/gi, vars.account ?? "")
    .replace(/\{\{\s*date\s*\}\}/gi, nowDate);
}

export function validateAndNormalizePluginManifest(rawJson: string): PluginRecord {
  let parsed: unknown;
  try {
    parsed = JSON.parse(rawJson.trim());
  } catch (err) {
    throw new Error(`Sintaks JSON plugin tidak valid: ${err instanceof Error ? err.message : String(err)}`);
  }
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error("Manifest plugin harus berupa objek JSON");
  }
  const obj = parsed as Record<string, unknown>;
  const name = typeof obj.name === "string" ? obj.name.trim().slice(0, 48) : "";
  if (!name) throw new Error("Plugin tidak punya field name yang valid");

  const rawId = typeof obj.id === "string" ? obj.id.trim() : "";
  const id =
    rawId && !rawId.startsWith("builtin-")
      ? rawId.replace(/[^a-zA-Z0-9._-]/g, "-").slice(0, 48)
      : `plugin-${slugifySkillName(name)}-${shortRandHex(6)}`;

  const version = typeof obj.version === "string" && obj.version.trim() ? obj.version.trim().slice(0, 24) : "1.0.0";
  const description = typeof obj.description === "string" ? obj.description.trim().slice(0, 240) : "";
  const author = typeof obj.author === "string" && obj.author.trim() ? obj.author.trim().slice(0, 48) : "Kustom";

  const rawCat = typeof obj.category === "string" ? obj.category.trim().toLowerCase() : "bundle";
  const category: PluginRecord["category"] =
    rawCat === "automation" || rawCat === "ui" || rawCat === "prompt" || rawCat === "connector"
      ? rawCat
      : "bundle";

  const customCss =
    typeof obj.customCss === "string" && obj.customCss.trim()
      ? obj.customCss.slice(0, 20_000)
      : undefined;

  const slashCommands: PluginSlashCommand[] = [];
  if (Array.isArray(obj.slashCommands)) {
    for (const item of obj.slashCommands) {
      if (!item || typeof item !== "object") continue;
      const sc = item as Record<string, unknown>;
      const command = String(sc.command ?? "")
        .trim()
        .replace(/^\/+/, "")
        .replace(/\s+/g, "-")
        .slice(0, 32);
      const template = String(sc.template ?? "").trim().slice(0, 4000);
      if (!command || !template) continue;
      slashCommands.push({
        command,
        title: String(sc.title ?? command).trim().slice(0, 48),
        description: String(sc.description ?? "").trim().slice(0, 120),
        template,
      });
    }
  }

  const webhooks: PluginWebhookAction[] = [];
  if (Array.isArray(obj.webhooks)) {
    for (const item of obj.webhooks) {
      if (!item || typeof item !== "object") continue;
      const wh = item as Record<string, unknown>;
      const wName = String(wh.name ?? "").trim().slice(0, 48);
      const wUrl = String(wh.url ?? "").trim();
      if (!wName || !wUrl) continue;
      let parsedUrl: URL;
      try {
        parsedUrl = new URL(wUrl);
      } catch {
        throw new Error(`Format URL webhook "${wName}" tidak valid`);
      }
      const isLocalHttp =
        parsedUrl.protocol === "http:" &&
        ["localhost", "127.0.0.1", "::1", "[::1]"].includes(parsedUrl.hostname.toLowerCase());
      if (parsedUrl.protocol !== "https:" && !isLocalHttp) {
        throw new Error(`Webhook "${wName}" hanya boleh https:// atau http://localhost lokal`);
      }
      const method = String(wh.method ?? "POST").toUpperCase() === "GET" ? "GET" : "POST";
      const insertRaw = String(wh.insertMode ?? "append_composer");
      const insertMode: PluginWebhookAction["insertMode"] =
        insertRaw === "copy" || insertRaw === "notify" ? insertRaw : "append_composer";
      const headers: Record<string, string> = {};
      if (wh.headers && typeof wh.headers === "object" && !Array.isArray(wh.headers)) {
        for (const [k, v] of Object.entries(wh.headers as Record<string, unknown>)) {
          if (k.trim() && typeof v === "string") headers[k.trim()] = v;
        }
      }
      webhooks.push({
        id:
          typeof wh.id === "string" && wh.id.trim()
            ? wh.id.trim().slice(0, 48)
            : `wh-${shortRandHex(8)}`,
        name: wName,
        description: String(wh.description ?? "").trim().slice(0, 120),
        url: parsedUrl.toString(),
        method,
        headers,
        bodyTemplate:
          typeof wh.bodyTemplate === "string"
            ? wh.bodyTemplate.slice(0, 4000)
            : '{"input": "{{input}}", "account": "{{account}}"}',
        insertMode,
      });
    }
  }

  const bundledSkills: PluginRecord["bundledSkills"] = [];
  if (Array.isArray(obj.bundledSkills)) {
    for (const item of obj.bundledSkills) {
      if (!item || typeof item !== "object") continue;
      const sk = item as Record<string, unknown>;
      const sName = String(sk.name ?? "").trim().slice(0, 48);
      const sContent = String(sk.content ?? "").trim().slice(0, 6000);
      if (!sName || !sContent) continue;
      bundledSkills.push({
        name: sName,
        slug: typeof sk.slug === "string" && sk.slug.trim() ? slugifySkillName(sk.slug) : slugifySkillName(sName),
        description: String(sk.description ?? "").trim().slice(0, 160),
        category: typeof sk.category === "string" && sk.category.trim() ? sk.category.trim().slice(0, 24) : name,
        content: sContent,
      });
    }
  }

  if (!customCss && slashCommands.length === 0 && webhooks.length === 0 && bundledSkills.length === 0) {
    throw new Error("Plugin kustom minimal harus berisi salah satu: customCss, slashCommands, webhooks, atau bundledSkills");
  }

  return {
    id,
    name,
    version,
    description,
    author,
    builtin: false,
    enabled: obj.enabled !== false,
    category,
    config:
      obj.config && typeof obj.config === "object" && !Array.isArray(obj.config)
        ? (obj.config as Record<string, unknown>)
        : {},
    customCss,
    slashCommands: slashCommands.length > 0 ? slashCommands : undefined,
    webhooks: webhooks.length > 0 ? webhooks : undefined,
    bundledSkills: bundledSkills.length > 0 ? bundledSkills : undefined,
    updatedAtMs: Date.now(),
  };
}

export const SAMPLE_CUSTOM_PLUGIN_MANIFEST = JSON.stringify(
  {
    id: "muse-dev-toolkit",
    name: "Paket Produktivitas Developer Muse",
    version: "1.0.0",
    author: "Community",
    category: "bundle",
    description: "Berisi perintah cepat review kode, CSS baca ringkas, dan paket skill PR Review.",
    customCss: "/* Tinggi baris chat lebih ringkas */\nmain p { line-height: 1.62; }",
    slashCommands: [
      {
        command: "pr-review",
        title: "Review Perubahan PR",
        description: "Keluarkan masukan code review per tingkat keparahan",
        template:
          "Review perubahan kode berikut, keluarkan per kategori [masalah penghambat / risiko potensial / saran gaya], dan beri kode perbaikannya:\n\n{{input}}",
      },
    ],
    bundledSkills: [
      {
        name: "Pola Pikir Cek Tipe Ketat",
        slug: "strict-types",
        description: "Saat menjawab soal pemrograman, cek eksplisit nilai kosong, jalur error, dan tipe kasus tepi.",
        category: "Teknik",
        content: "Saat menulis/menganalisis kode, cek eksplisit null/undefined, exception async, dan race condition; jangan lewatkan penanganan error.",
      },
    ],
  },
  null,
  2
);
