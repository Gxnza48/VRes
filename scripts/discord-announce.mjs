// Anuncia una versión nueva en el canal de anuncios de Discord por webhook.
//
// Uso: node scripts/discord-announce.mjs v0.11.1 [--dry-run]
// Requiere la variable DISCORD_WEBHOOK_URL (secreto del repositorio). Sin ella no hace nada.
//
// Texto del anuncio, por orden de preferencia:
//   1. docs/anuncios/vX.Y.Z.md con dos secciones, `## English` y `## Español`, cada una con viñetas.
//   2. Las viñetas de esa versión en CHANGELOG.md (en español); en inglés queda una línea genérica.
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const MEMBER_ROLE_ID = "1576287245265014995";
const REPO_URL = "https://github.com/Gxnza48/VRes";
const SITE_URL = "https://vresolution.vercel.app";
const LIME = 0x9efa12;
const MAX_BULLETS = 6;

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const tag = process.argv[2];
const dryRun = process.argv.includes("--dry-run");

if (!tag || !/^v\d+\.\d+\.\d+$/.test(tag)) {
  console.error("Usage: node scripts/discord-announce.mjs vX.Y.Z [--dry-run]");
  process.exit(1);
}
const version = tag.slice(1);

/** Viñetas de una sección markdown (líneas que empiezan con «- » o «* »). */
function bullets(text) {
  return text
    .split(/\r?\n/)
    .filter((line) => /^\s*[-*]\s+/.test(line))
    .map((line) => line.replace(/^\s*[-*]\s+/, "").trim())
    .filter(Boolean);
}

/** Acorta una viñeta del CHANGELOG: el título en negrita si lo tiene, si no la primera frase. */
function short(item) {
  const bold = item.match(/^\*\*(.+?)\*\*/);
  let text = bold ? bold[1] : item.split(/(?<=[.:])\s/)[0];
  text = text.replace(/\[([^\]]+)\]\([^)]+\)/g, "$1").replace(/[\s.:]+$/, "");
  return text.length > 140 ? `${text.slice(0, 137)}…` : text;
}

function fromAnnounceFile() {
  const file = join(root, "docs", "anuncios", `${tag}.md`);
  if (!existsSync(file)) return null;
  const text = readFileSync(file, "utf8");
  const section = (name) => {
    const match = text.match(new RegExp(`^##\\s+${name}\\s*$([\\s\\S]*?)(?=^##\\s|(?![\\s\\S]))`, "m"));
    return match ? bullets(match[1]) : [];
  };
  const en = section("English");
  const es = section("Español");
  if (en.length === 0 || es.length === 0) {
    throw new Error(`${file} needs bullets under both "## English" and "## Español"`);
  }
  return { en, es };
}

function fromChangelog() {
  const text = readFileSync(join(root, "CHANGELOG.md"), "utf8");
  const escaped = version.replace(/\./g, "\\.");
  const match = text.match(new RegExp(`^## \\[${escaped}\\][^\\n]*\\n([\\s\\S]*?)(?=^## \\[|(?![\\s\\S]))`, "m"));
  if (!match) throw new Error(`CHANGELOG.md has no section for ${version}`);
  const es = bullets(match[1]).map(short);
  if (es.length === 0) throw new Error(`CHANGELOG.md section ${version} has no bullets`);
  return { en: ["Fixes and improvements — full list in the changelog."], es };
}

const notes = fromAnnounceFile() ?? fromChangelog();
const list = (items) => items.slice(0, MAX_BULLETS).map((item) => `• ${item}`).join("\n");

const description = [
  "**🇬🇧 What's new**",
  list(notes.en),
  "",
  "🔄 **Update from the app:** More → Updates.",
  "",
  "**🇪🇸 Novedades**",
  list(notes.es),
  "",
  "🔄 **Actualizá desde la app:** Más → Actualizaciones.",
].join("\n");

const body = {
  content: `<@&${MEMBER_ROLE_ID}> **VRes ${tag} is out!** · ¡Salió VRes ${tag}!`,
  allowed_mentions: { parse: [], roles: [MEMBER_ROLE_ID] },
  embeds: [
    {
      title: `VRes ${tag}`,
      url: `${REPO_URL}/releases/tag/${tag}`,
      color: LIME,
      description,
      footer: { text: `Changelog: ${REPO_URL}/blob/main/CHANGELOG.md · ${SITE_URL}` },
    },
  ],
};

if (dryRun) {
  console.log(JSON.stringify(body, null, 2));
  process.exit(0);
}

const webhook = process.env.DISCORD_WEBHOOK_URL;
if (!webhook) {
  console.log("DISCORD_WEBHOOK_URL is not set: skipping the Discord announcement.");
  process.exit(0);
}

const response = await fetch(webhook, {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify(body),
});
if (!response.ok) {
  console.error(`Discord webhook failed: ${response.status} ${await response.text()}`);
  process.exit(1);
}
console.log(`Announced ${tag} on Discord.`);
