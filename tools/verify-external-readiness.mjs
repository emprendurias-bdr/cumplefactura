// Readiness externa (paso external_readiness del gate): ¿qué falta para enviar a la AEAT de verdad?
//
// Qué comprueba: que la evidencia de escritorio Tauri pasó (ella ya cubre exe de release,
//   tauri-driver y WebDriver), que existen el binario del sidecar y su smoke en verde, el
//   certificado en el vault con su contraseña en el entorno, el permiso de envío real y la
//   aceptación externa validada. Lo normal es `blocked`, y no falla el gate por ello.
//   No hace llamadas de red ni abre certificados; rutas y referencias salen redactadas en
//   latest-external-readiness.json/.md.
// Cómo se ejecuta: `npm run validate:external-readiness`, después de los pasos cuya evidencia lee.
// Variables de entorno: CUMPLEFACTURA_EXTERNAL_CERT_REF (vault://certs/<id>), CUMPLEFACTURA_CERT_VAULT_DIR,
//   CUMPLEFACTURA_CERT_PASSWORD_<ID> o CUMPLEFACTURA_CERT_PASSWORD (solo se mira si existen),
//   CUMPLEFACTURA_SIDECAR_ALLOW_AEAT y CARGO_TARGET_DIR.
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { bullets, envEnabled, evidenceDir, evidenceMarkdown, pathInfo, readJson, releaseBinary, writeEvidence } from "./lib.mjs";

const releaseSidecar = releaseBinary("cumplefactura-sidecar");
const evidence = (name) => resolve(evidenceDir, `latest-${name}.json`);

const envSet = (name) => Boolean((process.env[name] ?? "").trim());

function section(id, title, checks) {
  const toEntry = (check) => ({ id: check.id, detail: check.detail });
  const blockers = checks.filter((check) => check.required && !check.ok).map(toEntry);
  const warnings = checks.filter((check) => !check.required && !check.ok).map(toEntry);
  return { id, title, status: blockers.length === 0 ? "ready" : "blocked", checks, blockers, warnings };
}

const tauriDesktopEvidence = readJson(evidence("tauri-desktop-e2e"));
const sidecarSmoke = readJson(evidence("sidecar-smoke"));
const externalAcceptance = readJson(evidence("external-acceptance-evidence"));

// Certificado: misma regla que el sidecar (vault://certs/<id>, id [A-Za-z0-9_-]).
const certRef = process.env.CUMPLEFACTURA_EXTERNAL_CERT_REF ?? "";
const certId = /^vault:\/\/certs\/[A-Za-z0-9_-]+$/.test(certRef) ? certRef.slice("vault://certs/".length) : "";
const vaultDir = process.env.CUMPLEFACTURA_CERT_VAULT_DIR ?? "";
const vaultInfo = pathInfo(vaultDir);
const certFileExists =
  Boolean(certId && vaultInfo.is_dir) &&
  ["p12", "pfx"].some((extension) => existsSync(resolve(vaultDir, `${certId}.${extension}`)));
const certPasswordEnv = certId ? `CUMPLEFACTURA_CERT_PASSWORD_${certId.toUpperCase().replace(/[^A-Z0-9]/g, "_")}` : "";

const sections = [
  section("tauri_desktop_e2e", "Tauri desktop E2E", [
    {
      id: "tauri_desktop_e2e_evidence_passed",
      ok: tauriDesktopEvidence?.status === "passed",
      required: true,
      detail: "Latest Tauri desktop E2E verifier evidence must be present and passed.",
      evidence: evidence("tauri-desktop-e2e"),
    },
  ]),
  section("sidecar", "VERI*FACTU sidecar", [
    {
      id: "sidecar_release_binary_exists",
      ok: pathInfo(releaseSidecar).exists,
      required: true,
      detail: "cumplefactura-sidecar must be built next to the release executable (cargo build --workspace --release).",
      evidence: releaseSidecar,
    },
    {
      id: "sidecar_smoke_passed",
      ok: sidecarSmoke?.status === "passed",
      required: true,
      detail: "Latest sidecar smoke (handshake, HMAC, fail-closed, exit on stdin close) must have passed.",
      evidence: evidence("sidecar-smoke"),
    },
  ]),
  section("certificate", "Certificate in local vault", [
    {
      id: "certificate_ref_valid",
      ok: Boolean(certId),
      required: true,
      detail: "CUMPLEFACTURA_EXTERNAL_CERT_REF must use vault://certs/<id> with [A-Za-z0-9_-].",
      evidence: certId ? "vault://certs/<redacted>" : "missing_or_invalid",
    },
    {
      id: "vault_dir_exists",
      ok: Boolean(vaultInfo.is_dir),
      required: true,
      detail: "CUMPLEFACTURA_CERT_VAULT_DIR must point to the local vault directory (the app defaults to <app data>/certs).",
      evidence: vaultDir ? "<redacted path checked>" : "missing",
    },
    {
      id: "vault_certificate_file_exists",
      ok: certFileExists,
      required: true,
      detail: "Vault must contain <id>.p12 or <id>.pfx for the certificate ref.",
      evidence: certFileExists ? "<redacted vault cert path checked>" : "missing",
    },
    {
      id: "certificate_password_env_present",
      ok: (certPasswordEnv && envSet(certPasswordEnv)) || envSet("CUMPLEFACTURA_CERT_PASSWORD"),
      required: true,
      detail: "Certificate password must be supplied by CUMPLEFACTURA_CERT_PASSWORD_<ID> or CUMPLEFACTURA_CERT_PASSWORD.",
      evidence: certPasswordEnv || "CUMPLEFACTURA_CERT_PASSWORD",
    },
  ]),
  section("real_verifactu_submission", "Real VERI*FACTU submission", [
    {
      id: "sidecar_allow_aeat_flag",
      ok: envEnabled("CUMPLEFACTURA_SIDECAR_ALLOW_AEAT"),
      required: true,
      detail: "CUMPLEFACTURA_SIDECAR_ALLOW_AEAT=1 makes the app start the sidecar with --allow-aeat.",
    },
    {
      id: "aeat_acceptance_evidence_validated",
      ok:
        externalAcceptance?.validation_status === "passed" &&
        externalAcceptance?.status === "accepted" &&
        externalAcceptance?.provider === "AEAT_VERIFACTU",
      required: true,
      detail: "External AEAT VERI*FACTU acceptance must be recorded through the validated redacted manifest intake.",
      evidence: { latest_external_acceptance: evidence("external-acceptance-evidence"), latest_status: externalAcceptance?.status ?? "missing" },
    },
  ]),
];

const blockers = sections.flatMap((item) => item.blockers.map((entry) => ({ section: item.id, ...entry })));
const warnings = sections.flatMap((item) => item.warnings.map((entry) => ({ section: item.id, ...entry })));

const result = {
  app: "CumpleFactura",
  generated_at: new Date().toISOString(),
  status: blockers.length === 0 ? "ready" : "blocked",
  gate_run_id: process.env.CUMPLEFACTURA_GATE_RUN_ID ?? null,
  sections,
  blockers,
  warnings,
  secret_policy: [
    "No secret values are emitted.",
    "Vault paths and certificate refs are redacted in evidence.",
    "This audit performs no network call and no certificate parsing.",
    "The sidecar HMAC secret is generated per session by the app and never stored, so it is not checked here.",
  ],
  limits: [
    "Blocked is an expected safe status until a real certificate, vault, flag and acceptance evidence exist.",
    "This audit proves readiness state only; it is not AEAT transmission, CSV retrieval or homologation.",
    "VERI*FACTU records are sent unsigned by design (RD 1007/2023 art. 16.3); AEAT authenticates the TLS client certificate.",
    "Production endpoints stay blocked unless the user enables real sending and confirms production in Ajustes; the environment variable never adds --allow-production.",
  ],
};

const md = evidenceMarkdown(
  "CumpleFactura external readiness",
  result,
  {
    Sections: [
      "| Section | Status | Blockers |",
      "|---|---:|---:|",
      ...sections.map((item) => `| ${item.title} | ${item.status} | ${item.blockers.length} |`),
    ],
    Blockers: blockers.length === 0 ? ["- none"] : blockers.map((item) => `- ${item.section}: ${item.id} - ${item.detail}`),
    Limits: bullets(result.limits),
  },
  [`Blockers: ${blockers.length}`, `Warnings: ${warnings.length}`],
);
const { jsonPath, mdPath } = writeEvidence("external-readiness", result, md);

console.log("CumpleFactura external readiness OK");
console.log(`Status: ${result.status}`);
console.log(`Blockers: ${blockers.length}`);
console.log(jsonPath);
console.log(mdPath);
