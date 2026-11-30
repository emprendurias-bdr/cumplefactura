// Contrato de UI (paso ui_contract del gate; también en CI).
//
// Qué comprueba: que los invoke() de src/**/*.{ts,tsx,js,jsx} coinciden con los comandos Tauri
//   registrados en src-tauri/src/lib.rs (ninguno sobra ni falta), y que existen las etiquetas,
//   guardas (disabled=…) y límites visibles del flujo fiscal, la declaración responsable leída
//   de docs/legal y que la contraseña del certificado no va al almacenamiento del navegador.
//   Imprime un resumen JSON; no escribe evidencia. Falla (exit 1) si falla cualquier comprobación.
// Cómo se ejecuta: `npm run validate:ui-contract`.
// Variables de entorno: ninguna.
import fs from "node:fs";
import path from "node:path";
import ts from "typescript";
import { root } from "./lib.mjs";

const srcDir = path.join(root, "src");

function listSourceFiles(dir) {
  const out = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === "_blobs" || entry.name === "node_modules") continue;
      out.push(...listSourceFiles(full));
      continue;
    }
    if (/\.(tsx?|jsx?)$/.test(entry.name)) out.push(full);
  }
  return out;
}

const sourceFiles = listSourceFiles(srcDir);
const sourceText = sourceFiles.map((file) => fs.readFileSync(file, "utf8")).join("\n");

const invokedCommands = new Set();

for (const file of sourceFiles) {
  const text = fs.readFileSync(file, "utf8");
  const kind = file.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  const sourceFile = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, kind);
  function visit(node) {
    if (
      ts.isCallExpression(node) &&
      ts.isIdentifier(node.expression) &&
      node.expression.text === "invoke" &&
      node.arguments.length > 0 &&
      ts.isStringLiteralLike(node.arguments[0])
    ) {
      invokedCommands.add(node.arguments[0].text);
    }
    ts.forEachChild(node, visit);
  }
  visit(sourceFile);
}

/** Las pantallas reciben un hook por dominio (`m`, `vf`, `docs`, `rec`); se compara sin ese prefijo. */
const unprefixedSource = sourceText.replace(/\b(?:p|m|vf|docs|rec)\./g, "");

function includesGuard(snippet) {
  return unprefixedSource.includes(snippet);
}

function includesText(text) {
  return sourceText.includes(text);
}

const checks = [
  ...[
    "company_create",
    "company_update",
    "company_list",
    "app_defaults_get",
    "app_settings_get",
    "app_settings_update",
    "company_series_configure",
    "company_series_list",
    "product_upsert",
    "product_list",
    "customer_upsert",
    "customer_list",
    "invoice_draft_create",
    "invoice_issue",
    "invoice_next_number_preview",
    "invoice_list",
    "invoice_export_pdf",
    "invoice_export_json",
    "invoice_export_csv",
    "libro_expedidas_export",
    "fiscal_audit_export",
    "audit_list",
    "fiscal_record_list",
    "fiscal_chain_verify",
    "backup_export",
    "backup_restore",
    "verifactu_xml_draft_export",
    "verifactu_xml_anulacion_draft_export",
    "verifactu_submit_preflight",
    "remision_run",
    "remision_status",
    "verifactu_submission_list",
    "verifactu_pending_anulacion",
    "invoice_anulacion_rejection",
    "invoice_void_desist",
    "rectification_advice",
    "commercial_document_list",
    "commercial_document_get",
    "commercial_document_save_draft",
    "commercial_document_delete_draft",
    "commercial_document_send",
    "commercial_document_set_status",
    "commercial_document_derive",
    "commercial_document_to_invoice_draft",
    "commercial_document_pdf",
    "recurring_list",
    "recurring_save",
    "recurring_set_active",
    "recurring_delete",
    "recurring_generate_due",
    "recurring_preview",
  ].map((command) => ({
    id: `invoke:${command}`,
    ok: invokedCommands.has(command),
    detail: `Tauri command ${command} is wired from the UI.`,
  })),
  // Textos visibles del flujo (viven en src/i18n/es.ts).
  ...[
    "Prepara CumpleFactura",
    "Rellenar con datos de ejemplo",
    "Guardar y seguir",
    "Guardar serie y seguir",
    "Empezar a facturar",
    "Elegir carpeta",
    "Guardar empresa",
    "Nueva empresa",
    "Nuevo cliente",
    "Guardar cliente",
    "Nuevo producto",
    "Guardar producto",
    "Usar en factura",
    "Guardar serie",
    "Usar {ejemplo}",
    "Nueva factura",
    "Factura para",
    "Serie de esta factura",
    "Se numerará",
    "Añadir línea",
    "Dto. %",
    "IRPF %",
    "Guardar borrador",
    "Emitir factura",
    "¿Emitir la factura {n}?",
    "Lo entiendo",
    "Emitiendo…",
    "Ver propuesta",
    "Emitir rectificativa",
    "la causa jurídica la decides tú",
    "Buscar facturas",
    "Más filtros",
    "Limpiar",
    "Envío AEAT",
    "Anterior",
    "Siguiente",
    "Comprobar integridad",
    "Cadena de registros",
    "Conexión y certificado",
    "Envíos a la AEAT",
    "Exportar XML",
    "Comprobación previa",
    "Enviar a la AEAT",
    "Reintentar ahora",
    "Sin remitir",
    "Cerrar igualmente",
    "Contraseña del certificado",
    "Solo durante esta sesión",
    "Recordar en este equipo",
    "Pendiente de aprobar",
    "Sin confirmar",
    "Reintentar",
    "Herramientas técnicas",
    "Certificado vault",
    "Exportar auditoría",
    "Exportar CSV",
    "Libro de expedidas",
    "Incluir facturas anuladas",
    "Exportar JSON",
    "Descargar PDF",
    "Crear copia de seguridad",
    "Validar copia",
    "Restaurar",
    "QR tributario:",
    "Factura verificable en la sede electrónica de la AEAT.",
    "Presupuestos, proformas y albaranes.",
    "Facturas que se repiten.",
    "Facturar juntos",
    "Convertir en factura",
    "Generar ahora",
    "Nueva plantilla",
    "Se guarda en este equipo.",
    "Vista previa · PDF",
  ].map((label) => ({
    id: `label:${label}`,
    ok: includesText(label),
    detail: `Visible workflow label '${label}' exists.`,
  })),
  ...[
    "disabled={!canDraft}",
    "disabled={!onboardingReady}",
    "disabled={!canIssue}",
    "disabled={!issued}",
    "disabled={!canPreflight || !pkgForThis}",
    "disabled={!canRetryNow}",
    "disabled={!validated}",
    "disabled={reason !== null}",
  ].map((snippet) => ({
    id: `guard:${snippet}`,
    ok: includesGuard(snippet),
    detail: `UI guard '${snippet}' exists.`,
  })),
  ...[
    "Se envía sola a la AEAT.",
    "se reintenta al abrir la app y al menos cada hora",
    "sin llamada AEAT real ni CSV",
    "el gate no llama a AEAT",
    "Solo el sidecar local con HMAC y certificado puede llamar a la AEAT",
    "Más seguro: nadie puede leerla después de cerrar la app.",
    "Documento sin valor fiscal",
    "Nunca se emite nada sola.",
    "Comprueba con tu asesor",
    "discount_rate_basis_points",
  ].map((text) => ({
    id: `limit:${text}`,
    ok: includesText(text),
    detail: `Visible limit '${text}' exists.`,
  })),
];

// La contraseña del certificado vive solo en memoria: nunca en el almacenamiento del navegador.
checks.push({
  id: "secret:certificate_password_not_in_web_storage",
  ok: !/(localStorage|sessionStorage)[^\n]*[Pp]assword|[Pp]assword[^\n]*(localStorage|sessionStorage)/.test(sourceText),
  detail: "certificate password is never written to localStorage/sessionStorage.",
});

// L2: la declaración responsable se muestra en Ajustes › Acerca de, leída del documento legal al
// compilar (sin copias en src/). El documento debe conservar el formato que lee src/legal/declaracion.ts.
const declaracionMd = fs.readFileSync(path.join(root, "docs", "legal", "DECLARACION_RESPONSABLE_SIF.md"), "utf8").replace(/\r\n/g, "\n");
const declaracionBody = declaracionMd.slice(Math.max(0, declaracionMd.indexOf("\n## 2."))).split(/\n---\n/)[1] ?? "";
checks.push(
  {
    id: "legal:declaracion_imported_from_doc",
    ok: includesText('docs/legal/DECLARACION_RESPONSABLE_SIF.md?raw"') && includesText("AjustesAcerca"),
    detail: "Ajustes › Acerca de renders the declaration from docs/legal/DECLARACION_RESPONSABLE_SIF.md.",
  },
  {
    id: "legal:declaracion_format",
    ok: ["a", "c", "h", "i", "k"].every((letter) => new RegExp(`^${letter}\\) \\*\\*`, "m").test(declaracionBody)),
    detail: "Declaration section 2 sits between '---' rules and keeps letters a), c), h), i), k).",
  },
  {
    id: "legal:declaracion_not_duplicated",
    ok: !includesText("cumple con lo dispuesto en el artículo 29.2.j)"),
    detail: "Declaration text is not copied into src/.",
  },
);

// Registro Rust: cada comando invocado existe y cada comando registrado se usa.
const libRs = fs.readFileSync(path.join(root, "src-tauri", "src", "lib.rs"), "utf8");
const registeredCommands = new Set([...libRs.matchAll(/commands::\w+::(\w+)/g)].map((match) => match[1]));
const notRegistered = [...invokedCommands].filter((command) => !registeredCommands.has(command));
const notInvoked = [...registeredCommands].filter((command) => !invokedCommands.has(command));
checks.push(
  {
    id: "registry:invoked_commands_are_registered",
    ok: notRegistered.length === 0,
    detail: `UI invokes only registered commands. Missing: ${notRegistered.join(", ") || "none"}.`,
  },
  {
    id: "registry:registered_commands_are_invoked",
    ok: notInvoked.length === 0,
    detail: `Every registered command is used by the UI. Unused: ${notInvoked.join(", ") || "none"}.`,
  },
);

const failed = checks.filter((check) => !check.ok);
const summary = {
  app: "CumpleFactura",
  status: failed.length === 0 ? "passed" : "failed",
  source: srcDir,
  scanned_files: sourceFiles.map((file) => path.relative(root, file)),
  invoked_commands: [...invokedCommands].sort(),
  registered_commands: [...registeredCommands].sort(),
  checks,
  failed: failed.map((check) => check.id),
};

console.log(JSON.stringify(summary, null, 2));

if (failed.length > 0) {
  process.exit(1);
}
