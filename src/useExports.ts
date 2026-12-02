/**
 * Exportaciones y copias del núcleo (PDF, JSON, CSV, auditoría, libro de expedidas, copia de
 * seguridad y restauración) con el resultado de la última de cada una. Se compone dentro de
 * useCumpleFactura: las pantallas lo ven como parte de `m`.
 */
import { invoke } from "@tauri-apps/api/core";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { t } from "./i18n/es";
import { action, need } from "./lib/action";
import type { AppDefaults, BackupRestoreResult, BackupResult, Company, ExportResult, PathKey } from "./types";
import { toast } from "./ui/Toast";

type Deps = {
  company: Company | null;
  paths: Record<PathKey, string>;
  setPath: (key: PathKey, value: string) => void;
  takePath: (key: PathKey) => string;
  exportDir: string;
  appDefaults: AppDefaults | null;
  refreshData: () => Promise<void>;
};

export function useExports({ company, paths, setPath, takePath, exportDir, appDefaults, refreshData }: Deps) {
  const [backup, setBackup] = useState<BackupResult | null>(null);
  const [restore, setRestore] = useState<BackupRestoreResult | null>(null);
  const [pdfResult, setPdfResult] = useState<string | null>(null);
  const [jsonResult, setJsonResult] = useState<ExportResult | null>(null);
  const [csvResult, setCsvResult] = useState<ExportResult | null>(null);
  const [auditExportResult, setAuditExportResult] = useState<ExportResult | null>(null);

  async function pickRestoreFile() {
    const selected = await openDialog({
      title: t("dialogo.copia"),
      defaultPath: paths.restore || exportDir || appDefaults?.export_dir,
      multiple: false,
      directory: false,
      filters: [{ name: t("dialogo.filtroCopia"), extensions: ["sqlite", "sqlite3", "db"] }],
    });
    if (typeof selected === "string") {
      setPath("restore", selected);
      // Otra copia: la validación anterior ya no vale para restaurar esta.
      setRestore(null);
    }
  }

  const exportBackup = action(t("ok.copia"), () => invoke<BackupResult>("backup_export", { targetPath: takePath("backup") }), setBackup);
  /** F3: `confirm = false` solo valida; `true` restaura con copia previa y vuelta atrás si falla. */
  const restoreBackup = action(
    null,
    (confirm: boolean) => invoke<BackupRestoreResult>("backup_restore", { sourcePath: paths.restore, confirm }),
    async (result) => {
      setRestore(result);
      if (result.status === "restored") await refreshData();
    },
  );
  const exportPdf = action(
    t("ok.pdf"),
    (invoiceId: string) => invoke<string>("invoice_export_pdf", { invoiceId, targetPath: takePath("pdf") }),
    setPdfResult,
  );
  const exportJson = action(
    t("ok.json"),
    (invoiceId: string) => invoke<ExportResult>("invoice_export_json", { invoiceId, targetPath: takePath("json") }),
    setJsonResult,
  );
  const exportCsv = action(t("ok.csv"), () => invoke<ExportResult>("invoice_export_csv", { filters: null, targetPath: takePath("csv") }), setCsvResult);
  /** X1: libro registro de expedidas de la empresa activa entre `from` y `to` (ISO); con
   *  `includeVoid`, las anuladas salen a cero y se añade la columna `estado`. Ruta con el
   *  diálogo nativo; si se cancela no hace nada. Rust no sobrescribe un fichero existente. */
  const exportLibroExpedidas = action(
    null,
    async (from: string, to: string, includeVoid = false) => {
      const companyId = need(company?.id, t("error.sinEmpresa"));
      const targetPath = await saveDialog({
        title: t("libro.titulo"),
        defaultPath: exportDir || appDefaults?.export_dir,
        filters: [{ name: "CSV", extensions: ["csv"] }],
        canCreateDirectories: true,
      });
      if (typeof targetPath !== "string") return null;
      return invoke<ExportResult>("libro_expedidas_export", { companyId, from, to, targetPath, includeVoid });
    },
    (result) => {
      if (result) toast(t("ok.libro", { ruta: result.target_path }), "ok");
    },
  );
  const exportFiscalAudit = action(
    t("ok.auditoria"),
    () => invoke<ExportResult>("fiscal_audit_export", { filters: null, targetPath: takePath("audit") }),
    setAuditExportResult,
  );

  return {
    backup,
    restore,
    pdfResult,
    jsonResult,
    csvResult,
    auditExportResult,
    pickRestoreFile,
    exportBackup,
    restoreBackup,
    exportPdf,
    exportJson,
    exportCsv,
    exportLibroExpedidas,
    exportFiscalAudit,
  };
}
