import { AUTO_ROUTE_COOLDOWN_MS, evaluateAccountQuota } from "./quota";
import type {
  ExternalAgentRecord,
  GroupChatRecord,
  GroupSharedSkill,
  MemberKey,
  MemberKind,
  MuseAccountRecord,
} from "./types";

export function memberKeyId(key: MemberKey): string {
  return `${key.kind}:${key.id}`;
}

export function memberKeysEqual(a: MemberKey, b: MemberKey): boolean {
  return a.kind === b.kind && a.id === b.id;
}

export interface EligibleMember {
  key: MemberKey;
  alias: string;
}

function startsWithIgnoreCase(haystack: string, needle: string): number | null {
  if (!needle) return null;
  if (haystack.slice(0, needle.length).toLowerCase() === needle.toLowerCase()) {
    return needle.length;
  }
  return null;
}

function isAsciiAlnum(ch: string | undefined): boolean {
  return Boolean(ch && /^[a-z0-9]$/i.test(ch));
}

/**
 * Parses @all / @全体 / @member mentions from message text.
 */
export function parseAtMentions(
  content: string,
  eligibleMembers: EligibleMember[]
): { mentionAll: boolean; mentionedKeys: MemberKey[]; mentionedChannels: MemberKind[] } {
  const sorted = [...eligibleMembers].sort((a, b) => b.alias.length - a.alias.length);
  const mentionedKeys: MemberKey[] = [];
  const mentionedChannels: MemberKind[] = [];
  let mentionAll = false;

  const channelAliases: Array<[string, MemberKind]> = [
    ["muse", "muse"],
    ["api", "api"],
    ["cli", "cli"],
  ];

  let idx = 0;
  while (idx < content.length) {
    const ch = content[idx];
    if (ch !== "@" && ch !== "＠") {
      idx += 1;
      continue;
    }
    const prev = idx > 0 ? content[idx - 1] : undefined;
    if (isAsciiAlnum(prev)) {
      idx += 1;
      continue;
    }
    const after = content.slice(idx + 1);
    if (
      after.startsWith("semua anggota") ||
      after.startsWith("semua") ||
      after.startsWith("全体成员") ||
      after.startsWith("全体") ||
      after.startsWith("所有人") ||
      (startsWithIgnoreCase(after, "all") !== null && !isAsciiAlnum(after[3]))
    ) {
      mentionAll = true;
      idx += 1;
      continue;
    }

    let matchedMember = false;
    for (const item of sorted) {
      const mLen = startsWithIgnoreCase(after, item.alias);
      if (mLen !== null) {
        const lastChar = item.alias[item.alias.length - 1];
        const nextChar = after[mLen];
        if (isAsciiAlnum(lastChar) && isAsciiAlnum(nextChar)) continue;
        if (!mentionedKeys.some((k) => memberKeysEqual(k, item.key))) {
          mentionedKeys.push(item.key);
        }
        idx += 1 + mLen;
        matchedMember = true;
        break;
      }
    }
    if (matchedMember) continue;

    let matchedChannel = false;
    for (const [label, kind] of channelAliases) {
      const mLen = startsWithIgnoreCase(after, label);
      if (mLen !== null && !isAsciiAlnum(after[mLen])) {
        if (!mentionedChannels.includes(kind)) {
          mentionedChannels.push(kind);
        }
        idx += 1 + mLen;
        matchedChannel = true;
        break;
      }
    }
    if (!matchedChannel) idx += 1;
  }

  return { mentionAll, mentionedKeys, mentionedChannels };
}

export function stripRoutingMentions(
  content: string,
  eligibleMembers: EligibleMember[]
): string {
  const aliases = [...eligibleMembers.map((m) => m.alias), "semua anggota", "semua", "全体成员", "全体", "所有人", "all", "muse", "api", "cli"].sort(
    (a, b) => b.length - a.length
  );

  let out = "";
  let i = 0;
  while (i < content.length) {
    const ch = content[i];
    if ((ch === "@" || ch === "＠") && !(i > 0 && isAsciiAlnum(content[i - 1]))) {
      const after = content.slice(i + 1);
      let matchLen: number | null = null;
      for (const alias of aliases) {
        const len = startsWithIgnoreCase(after, alias);
        if (len !== null) {
          const lastChar = alias[alias.length - 1];
          const nextChar = after[len];
          if (isAsciiAlnum(lastChar) && isAsciiAlnum(nextChar)) continue;
          matchLen = len;
          break;
        }
      }
      if (matchLen !== null) {
        i += 1 + matchLen;
        while (i < content.length && /[ \t、]/.test(content[i])) i += 1;
        continue;
      }
    }
    out += ch;
    i += 1;
  }

  const cleaned = out.replace(/^[\s，,、：:]+/, "").trim();
  return cleaned || content.trim();
}

export interface AutoRouteContext {
  accounts: MuseAccountRecord[];
  externalAgents: ExternalAgentRecord[];
  group: GroupChatRecord;
  busyMemberIds: Set<string>;
  cooldownUntilMs: Map<string, number>;
  videoCooldownUntilMs?: Record<string, number>;
  lastAssignedMs: Map<string, number>;
  stickyChannelAccount: Map<string, MemberKey>;
  nowMs?: number;
}

/**
 * Selects the best available account for a channel (e.g. "muse") by remaining quota,
 * skipping depleted/needs_auth/cooling-down/busy accounts when healthier options exist.
 */
export function selectAutoChannelAccount(
  ctx: AutoRouteContext,
  channel: MemberKind,
  eligibleMembers: EligibleMember[],
  excluded: MemberKey[]
): EligibleMember {
  const now = ctx.nowMs ?? Date.now();
  const channelLabel = channel === "muse" ? "Muse" : channel === "api" ? "OpenAI API" : "CLI Lokal";
  const candidatesRaw = eligibleMembers.filter(
    (m) => m.key.kind === channel && !excluded.some((ex) => memberKeysEqual(ex, m.key))
  );

  if (candidatesRaw.length === 0) {
    throw new Error(`Tidak ada anggota tersedia di kanal "${channelLabel}"`);
  }

  const usable: Array<{
    member: EligibleMember;
    inCooldown: boolean;
    isBusy: boolean;
    tier: number;
    effectiveUsedPercent: number;
    stickyOk: boolean;
    lastAssigned: number;
  }> = [];

  for (const m of candidatesRaw) {
    const latestMsg = [...ctx.group.messages]
      .reverse()
      .find((msg) => msg.role === "assistant" && msg.sender && memberKeysEqual(msg.sender, m.key));
    if (latestMsg?.status === "needs_auth") continue;

    let evalQuota = { depleted: false, stickyOk: true, tier: 3, effectiveUsedPercent: 50 };
    if (m.key.kind === "muse") {
      const acc = ctx.accounts.find((a) => a.id === m.key.id);
      if (!acc || acc.authState === "logged_out") continue;
      evalQuota = evaluateAccountQuota(acc);
    }
    if (evalQuota.depleted) continue;

    const keyStr = memberKeyId(m.key);
    const isBusy =
      ctx.busyMemberIds.has(keyStr) ||
      ctx.group.messages.some(
        (msg) =>
          msg.sender &&
          memberKeysEqual(msg.sender, m.key) &&
          (msg.status === "queued" || msg.status === "sending" || msg.status === "streaming")
      );
    const videoCdUntil = m.key.kind === "muse" ? Number(ctx.videoCooldownUntilMs?.[m.key.id] ?? 0) : 0;
    const inCooldown = (ctx.cooldownUntilMs.get(keyStr) ?? 0) > now || (Number.isFinite(videoCdUntil) && videoCdUntil > now);
    const lastAssigned = ctx.lastAssignedMs.get(keyStr) ?? 0;

    usable.push({
      member: m,
      inCooldown,
      isBusy,
      tier: evalQuota.tier,
      effectiveUsedPercent: evalQuota.effectiveUsedPercent,
      stickyOk: evalQuota.stickyOk,
      lastAssigned,
    });
  }

  if (usable.length === 0) {
    throw new Error(`Semua akun di kanal "${channelLabel}" kuotanya habis atau menunggu otorisasi`);
  }

  const stickyKey = ctx.stickyChannelAccount.get(`${ctx.group.id}:${channel}`);
  if (stickyKey) {
    const sticky = usable.find((c) => memberKeysEqual(c.member.key, stickyKey));
    if (sticky && !sticky.isBusy && !sticky.inCooldown && sticky.stickyOk) {
      return sticky.member;
    }
  }

  usable.sort((a, b) => {
    if (a.inCooldown !== b.inCooldown) return a.inCooldown ? 1 : -1;
    if (a.isBusy !== b.isBusy) return a.isBusy ? 1 : -1;
    if (a.tier !== b.tier) return a.tier - b.tier;
    if (a.effectiveUsedPercent !== b.effectiveUsedPercent) {
      return a.effectiveUsedPercent - b.effectiveUsedPercent;
    }
    return a.lastAssigned - b.lastAssigned;
  });

  return usable[0].member;
}

export function buildGroupMemberPrompt(params: {
  group: GroupChatRecord;
  memberKey: MemberKey;
  memberAlias: string;
  eligibleMembers: EligibleMember[];
  rawUserContent: string;
  stageInstruction?: string | null;
  includeKnowledge: boolean;
  hopDepth?: number;
  extraSkills?: GroupSharedSkill[];
}): { systemPrompt: string; userPrompt: string; combinedWebPrompt: string } {
  const {
    group,
    memberKey,
    memberAlias,
    eligibleMembers,
    rawUserContent,
    stageInstruction,
    includeKnowledge,
    hopDepth = 0,
    extraSkills = [],
  } = params;

  const cleanQuestion = stripRoutingMentions(rawUserContent, eligibleMembers);
  const myRole = group.memberRoles.find((r) => memberKeysEqual(r.member, memberKey))?.role.trim() || "";
  const allSkills = [...group.sharedSkills, ...extraSkills].filter((s) => s.enabled && s.content.trim());

  const sysSections: string[] = [];
  if (includeKnowledge) {
    if (myRole) {
      sysSections.push(`[Peranmu]\n${myRole} (jawab terutama dari sudut pandang itu).`);
    }
    if (group.sharedContext.trim()) {
      sysSections.push(`[Konteks bersama grup]\n${group.sharedContext.trim().slice(0, 3200)}`);
    }
    if (allSkills.length > 0) {
      const lines = allSkills.map((sk) => `- "${sk.name.trim()}": ${sk.content.trim()}`);
      sysSections.push(`[Skill bersama aktif]\n${lines.join("\n").slice(0, 4200)}`);
    }
  }

  if (group.workflowMode === "a2a_relay") {
    const peers = eligibleMembers
      .filter((m) => !memberKeysEqual(m.key, memberKey))
      .map((m) => `@${m.alias}`);
    if (peers.length > 0 && hopDepth < group.maxRelayHops) {
      sysSections.push(
        `[Aturan relay A2A] Kamu adalah "${memberAlias}". Bila anggota lain perlu melanjutkan atau memverifikasi, sebut ${peers.join(" / ")} di akhir balasan untuk relay (sisa relay ${group.maxRelayHops - hopDepth} lompatan); bila kesimpulan sudah lengkap, tidak perlu menyebut siapa pun.`
      );
    }
  }

  const stageClean = (stageInstruction || "").trim();
  if (stageClean) {
    sysSections.push(`[Instruksi tahap]\n${stageClean}`);
  }

  const systemPrompt = sysSections.join("\n\n");
  const userPrompt = cleanQuestion;

  if (!systemPrompt) {
    return { systemPrompt: "", userPrompt, combinedWebPrompt: userPrompt };
  }

  const combinedWebPrompt = [
    systemPrompt,
    `[Pertanyaan saat ini]\n${userPrompt}`,
    "(Jawab langsung \"Pertanyaan saat ini\", jangan ulangi judul dalam kurung siku di atas)",
  ].join("\n\n");

  return { systemPrompt, userPrompt, combinedWebPrompt };
}

export function buildReviewStageInstruction(
  stage: "draft" | "critique" | "synthesis",
  draftText: string,
  draftAuthor: string,
  critiques: Array<{ author: string; content: string }> = []
): string {
  if (stage === "draft") {
    return "Kamu bertanggung jawab atas tahap \"Draft Awal\": beri dulu rencana/jawaban inti versi pertama yang terstruktur dan bisa diterapkan, untuk direview silang anggota berikutnya.";
  }
  if (stage === "critique") {
    return [
      `Kamu bertanggung jawab atas tahap \"Review Silang\". Berikut draft awal dari \"${draftAuthor}\":`,
      "---",
      draftText.slice(0, 3500),
      "---",
      "Tunjukkan yang terlewat, risiko kasus tepi, celah asumsi, atau titik optimasi draft itu, dan beri saran perbaikan konkret.",
    ].join("\n");
  }
  const critiqueSummary = critiques
    .map((c) => `[${c.author} — masukan review]\n${c.content.slice(0, 1800)}`)
    .join("\n\n");
  return [
    `Kamu bertanggung jawab atas tahap \"Finalisasi\". Berikut draft awal \"${draftAuthor}\" dan masukan review-nya:`,
    "--- Draft awal ---",
    draftText.slice(0, 2500),
    "--- Masukan review ---",
    critiqueSummary.slice(0, 4000),
    "---",
    "Serap saran yang masuk akal, perbaiki masalah yang ditemukan, keluarkan kesimpulan final.",
  ].join("\n");
}

export function buildCommanderStageInstruction(
  stage: "dispatch" | "execute" | "synthesize",
  commanderAlias: string,
  peers: Array<{ alias: string; role: string }>,
  planText = "",
  workerAlias = "",
  workerRole = "",
  workerResults: Array<{ author: string; content: string }> = []
): string {
  if (stage === "dispatch") {
    const roster = peers
      .map((p, idx) => `${idx + 1}. @${p.alias}${p.role ? ` (peran: ${p.role})` : ""}`)
      .join("\n");
    return [
      `Kamu adalah \"Commander (${commanderAlias})\" ronde ini, bertugas membagi tugas ke anggota ahli berikut:`,
      roster,
      "Keluarkan pembagian tugas yang jelas: untuk tiap anggota @nama, sebutkan tujuan subtugas, batas fokus, dan hasil yang harus diserahkan. Ringkas dan bisa dikerjakan.",
    ].join("\n");
  }
  if (stage === "execute") {
    return [
      `Kamu menjalankan subtugas ahli yang dibagi Commander \"${commanderAlias}\" (kamu adalah \"${workerAlias}\"${workerRole ? `, peran: ${workerRole}` : ""}).`,
      "--- Pembagian tugas commander ---",
      planText.slice(0, 3200),
      "---",
      "Fokus pada subtugas dan sudut pandang ahlimu, beri hasil atau analisis konkret yang bisa diverifikasi, tanpa mengulang bagian orang lain.",
    ].join("\n");
  }
  const resultsText = workerResults
    .map((r) => `[${r.author} — hasil kerja]\n${r.content.slice(0, 2000)}`)
    .join("\n\n");
  return [
    `Kamu adalah Commander \"${commanderAlias}\", sekarang masuk tahap \"Rangkuman & Keputusan\".`,
    "--- Pembagian tugasmu sebelumnya ---",
    planText.slice(0, 1600),
    "--- Hasil kerja para ahli ---",
    resultsText.slice(0, 4800),
    "---",
    "Gabungkan semua hasil ahli, putuskan perbedaan pendapat, lengkapi sambungannya, dan keluarkan kesimpulan akhir yang bisa dikerjakan plus daftar tindakan.",
  ].join("\n");
}

export function buildDiscussionRoundInstruction(
  roundIndex: number,
  totalRounds: number,
  memberAlias: string,
  prevRoundReplies: Array<{ author: string; content: string }>
): string {
  const prevSummary = prevRoundReplies
    .map((r) => `[${r.author}]\n${r.content.slice(0, 1500)}`)
    .join("\n\n");
  const isFinal = roundIndex >= totalRounds;
  return [
    `Diskusi terkelola multi-ronde, ronde ${roundIndex}/${totalRounds} (kamu adalah \"${memberAlias}\"). Berikut pendapat tiap anggota ronde sebelumnya:`,
    "---",
    prevSummary.slice(0, 4200),
    "---",
    isFinal
      ? "Ini ronde terakhir: kerucutkan langsung ke titik perbedaan, beri posisi inti akhirmu yang sudah direvisi dan saran penerapan (tanpa basa-basi)."
      : "Tanggapi langsung pendapat anggota lain: sebutkan yang kamu setujui/ragukan, lengkapi yang terlewat, dorong diskusi ke kesimpulan yang bisa dikerjakan.",
  ].join("\n");
}

export function summarizeLatestRoundForContext(group: GroupChatRecord): string | null {
  let lastUserIdx = -1;
  for (let i = group.messages.length - 1; i >= 0; i -= 1) {
    if (group.messages[i].role === "user") {
      lastUserIdx = i;
      break;
    }
  }
  if (lastUserIdx < 0) return null;
  const userMsg = group.messages[lastUserIdx];
  const replies = group.messages
    .slice(lastUserIdx + 1)
    .filter((m) => m.role === "assistant" && m.status === "done" && m.content.trim());
  if (replies.length === 0) return null;

  const topic = userMsg.content.replace(/\s+/g, " ").trim().slice(0, 42);
  const lines = [`[Rangkuman kesimpulan ronde ini · ${topic}]`];
  for (const rep of replies) {
    const snippet = rep.content.replace(/\s+/g, " ").trim().slice(0, 320);
    const stageTag = rep.stageLabel ? ` (${rep.stageLabel})` : "";
    lines.push(`- ${rep.senderName}${stageTag}: ${snippet}`);
  }
  return lines.join("\n");
}

export { AUTO_ROUTE_COOLDOWN_MS };
