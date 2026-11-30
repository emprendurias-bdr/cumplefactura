// Utilidades compartidas por las herramientas del gate regulatorio (tools/*.mjs).
//
// Antes cada script repetía su copia de estas funciones. Aquí solo hay utilidades
// sin estado: rutas del repo, hashes, lectura de JSON, la tabla de la matriz de
// evidencias y sus reglas, búsqueda de ejecutables, arranque del sidecar, escritura
// de evidencia JSON + Markdown y el cierre «OK / FAILED» que buscan el gate y los logs.
import { spawn, spawnSync } from "node:child_process";
import { createHash, createHmac, randomBytes } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";

/** Raíz del repositorio. */
export const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
/** Carpeta donde el gate deja la evidencia `latest-*.json/md`. */
export const evidenceDir = resolve(root, "tests/regulatory/evidence");

/**
 * Carpeta `target` de cargo: `CARGO_TARGET_DIR` (absoluta, o relativa a la raíz del repo,
 * que es el cwd de los scripts npm y del gate) o `<repo>/target`.
 */
export function cargoTargetDir(env = process.env) {
  const dir = env.CARGO_TARGET_DIR?.trim();
  return dir ? resolve(root, dir) : resolve(root, "target");
}

/** Binario de release `<target>/release/<name>[.exe]` (cumplefactura o cumplefactura-sidecar). */
export function releaseBinary(name) {
  return resolve(cargoTargetDir(), `release/${name}${process.platform === "win32" ? ".exe" : ""}`);
}

/** ¿Variable de entorno activada? Vale `1`, `true`, `yes` u `on`, sin distinguir mayúsculas. */
export function envEnabled(name, env = process.env) {
  return ["1", "true", "yes", "on"].includes((env[name] ?? "").trim().toLowerCase());
}

/** SHA-256 hexadecimal de un texto o buffer. */
export function sha256(data) {
  return createHash("sha256").update(data).digest("hex");
}

/** SHA-256 hexadecimal del contenido de un fichero. */
export function sha256File(path) {
  return sha256(readFileSync(path));
}

/** JSON del fichero, o `null` si no existe o no se puede leer. `onError` recibe el motivo. */
export function readJson(path, onError = () => {}) {
  try {
    return JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    onError(error.message);
    return null;
  }
}

/** Existencia, tipo y tamaño de una ruta. */
export function pathInfo(path) {
  if (!path || !existsSync(path)) return { exists: false };
  const stat = statSync(path);
  return { exists: true, is_file: stat.isFile(), is_dir: stat.isDirectory(), bytes: stat.size };
}

/** Lista de errores con su función `fail`. */
export function errorCollector() {
  const errors = [];
  return { errors, fail: (message) => errors.push(message) };
}

/**
 * Filas `| Promise | Source | Evidence | Limit |` de la sección `## Matrix` de
 * REGULATORY_EVIDENCE_MATRIX.md.
 */
export function parseMatrixRows(markdown) {
  const rows = [];
  let insideMatrix = false;
  for (const rawLine of markdown.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (line === "## Matrix") {
      insideMatrix = true;
      continue;
    }
    if (insideMatrix && line.startsWith("## ")) break;
    if (!insideMatrix || !line.startsWith("|") || /^\|\s*-+/.test(line)) continue;
    const cells = line
      .replace(/^\|/, "")
      .replace(/\|$/, "")
      .split("|")
      .map((cell) => cell.trim());
    if (cells.length === 4 && cells[0] !== "Promise") {
      rows.push({ promise: cells[0], source: cells[1], evidence: cells[2], limit: cells[3] });
    }
  }
  return rows;
}

/**
 * Reglas de las filas de la matriz, comunes a la matriz y al ledger: al menos 20 promesas,
 * ningún campo vacío/TBD/pendiente, evidencia ejecutable y un límite explicado.
 */
export function matrixRowErrors(rows) {
  const errors = [];
  if (rows.length < 20) {
    errors.push(`Matrix has too few rows (${rows.length}); expected at least 20 active promises.`);
  }
  rows.forEach((row, index) => {
    const rowNumber = index + 1;
    for (const [field, value] of Object.entries(row)) {
      if (!value || /^tbd$/i.test(value) || /\bpendiente\b/i.test(value)) {
        errors.push(`Row ${rowNumber} (${row.promise}) has weak ${field}: ${value || "<empty>"}`);
      }
    }
    // Sin «evidence» a secas: una fila debe nombrar un test, script, paso del gate o módulo.
    if (!/\b(cargo test|npm run|gate step|tests?|tools\/|services::|db::|domain::)\b/i.test(row.evidence)) {
      errors.push(`Row ${rowNumber} (${row.promise}) lacks executable evidence reference.`);
    }
    if (row.limit.length < 12) {
      errors.push(`Row ${rowNumber} (${row.promise}) has an underspecified limit.`);
    }
  });
  return errors;
}

/**
 * ¿Está disponible `command`? Busca en el PATH (`where.exe` en Windows, `which` en
 * el resto) y en `extraCandidates`. Devuelve `{ ok, paths }`.
 */
export function commandExists(command, extraCandidates = []) {
  const finder = process.platform === "win32" ? "where.exe" : "which";
  const result = spawnSync(finder, [command], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  const found = result.status === 0 ? result.stdout.split(/\r?\n/).map((line) => line.trim()).filter(Boolean) : [];
  const paths = [...new Set([...found, ...extraCandidates.filter((path) => path && existsSync(path))])];
  return { ok: paths.length > 0, paths };
}

/** Ubicaciones locales habituales de `tauri-driver` y `msedgedriver` en Windows. */
export function windowsDriverCandidates(command, edgeDriverPath = null) {
  const home = process.env.USERPROFILE ?? process.env.HOME ?? "";
  if (command === "tauri-driver.exe") return home ? [resolve(home, ".cargo/bin/tauri-driver.exe")] : [];
  // msedgedriver lo descarga el paquete `edgedriver`; su ruta llega en `edgeDriverPath`.
  if (command === "msedgedriver.exe") return edgeDriverPath ? [edgeDriverPath] : [];
  return [];
}

/**
 * Escribe `latest-<name>.json` y `latest-<name>.md` en la carpeta de evidencia.
 * Devuelve las dos rutas.
 */
export function writeEvidence(name, json, markdownLines) {
  mkdirSync(evidenceDir, { recursive: true });
  const jsonPath = resolve(evidenceDir, `latest-${name}.json`);
  const mdPath = resolve(evidenceDir, `latest-${name}.md`);
  writeFileSync(jsonPath, `${JSON.stringify(json, null, 2)}\n`, "utf8");
  writeFileSync(mdPath, `${markdownLines.join("\n")}\n`, "utf8");
  return { jsonPath, mdPath };
}

/**
 * Líneas del Markdown de evidencia: `# título`, `- Generated`/`- Status` de `result`, las
 * líneas `- …` de `details` y cada sección `## clave` con sus líneas tal cual.
 */
export function evidenceMarkdown(title, result, sections, details = []) {
  const lines = [`# ${title}`, "", `- Generated: ${result.generated_at}`, `- Status: ${result.status}`, ...details.map((line) => `- ${line}`)];
  for (const [heading, body] of Object.entries(sections)) lines.push("", `## ${heading}`, "", ...body);
  return lines;
}

/** `- texto` por elemento (listas de las secciones de evidencia). */
export const bullets = (items) => items.map((item) => `- ${item}`);

/**
 * Cierre de un verificador: `<name> OK` y `okLines` en stdout, o `<name> FAILED` y
 * `failLines` en stderr con exit 1. El gate y quien lee los logs buscan estas líneas.
 */
export function finish(name, passed, okLines, failLines = []) {
  if (!passed) {
    console.error(`${name} FAILED`);
    for (const line of failLines) console.error(line);
    process.exit(1);
  }
  console.log(`${name} OK`);
  for (const line of okLines) console.log(line);
}

/**
 * Arranca el sidecar como la app: secreto de sesión por stdin y handshake JSON en la
 * primera línea de stdout (máx. 10 s). `post` firma el cuerpo con HMAC (`key` para probar
 * firmas incorrectas) y devuelve `{ status, json }`. `exited` resuelve con el código de salida.
 */
export async function startSidecar(binary, args, { stderr = "ignore" } = {}) {
  const secret = randomBytes(32);
  const child = spawn(binary, args, { stdio: ["pipe", "pipe", stderr] });
  const exited = new Promise((done) => child.on("exit", (code) => done(code)));
  child.stdin.write(`${secret.toString("hex")}\n`);
  let timer;
  let handshake;
  try {
    // El parse va dentro del try: una primera línea que no sea JSON también mata al hijo.
    handshake = JSON.parse(await Promise.race([
      new Promise((done) => createInterface({ input: child.stdout }).once("line", done)),
      new Promise((_, fail) => {
        timer = setTimeout(() => fail(new Error("handshake timeout")), 10_000);
      }),
    ]));
  } catch (error) {
    child.kill();
    throw error;
  } finally {
    clearTimeout(timer);
  }
  const post = async (path, body, key = secret) => {
    const text = JSON.stringify(body);
    const response = await fetch(`http://127.0.0.1:${handshake.port}${path}`, {
      method: "POST",
      headers: { "content-type": "application/json", "x-signature": createHmac("sha256", key).update(text).digest("hex") },
      body: text,
    });
    return { status: response.status, json: await response.json() };
  };
  return { child, handshake, post, exited };
}
