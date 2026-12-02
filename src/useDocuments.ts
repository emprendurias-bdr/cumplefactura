/**
 * Documentos comerciales (F4, ESPEC §4): presupuestos, proformas y albaranes. Ninguno es fiscal:
 * no tocan series de factura, registros ni la cadena. Convertir crea un BORRADOR de factura que
 * se emite con la confirmación de siempre (se abre en `#/facturas/:id/editar`).
 * Series (R2, D7): `series` son las de presupuesto, proforma y albarán (P/PF/AL por defecto); un
 * documento nuevo no manda `series_code` y Rust usa la configurada.
 * Estado: lista y total de la pestaña activa, y `available`: si Rust aún no tiene los comandos,
 * la pantalla enseña el EmptyState explicativo en vez de botones que no funcionan.
 */
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { errorText, t } from "./i18n/es";
import { action, need, run } from "./lib/action";
import { href } from "./lib/routes";
import { isMissingCommand, quiet } from "./lib/tauri";
import { go } from "./shell/useRoute";
import type {
  CommercialDocument,
  CommercialDocumentInput,
  CommercialDocumentSummary,
  CommercialKind,
  CommercialSeriesConfig,
  CommercialStatus,
  Invoice,
} from "./types";
import { toast } from "./ui/Toast";
import type { Model } from "./useCumpleFactura";

export function useDocuments(m: Model) {
  const [items, setItems] = useState<CommercialDocumentSummary[]>([]);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [available, setAvailable] = useState<boolean | null>(null);
  const [current, setCurrent] = useState<CommercialDocument | null>(null);
  const [series, setSeries] = useState<CommercialSeriesConfig[]>([]);

  async function loadSeries() {
    if (!m.company) return;
    const companyId = m.company.id;
    setSeries(await quiet(() => invoke<CommercialSeriesConfig[]>("commercial_series_list", { companyId }), []));
  }
  const configureSeries = action(
    t("ok.seriesDocs"),
    async (rows: Pick<CommercialSeriesConfig, "kind" | "series_code" | "padding">[]) => {
      const owner = need(m.company, t("error.sinEmpresa"));
      // En serie: si una falla, las siguientes no se envían y el toast muestra el error.
      for (const row of rows)
        await invoke<CommercialSeriesConfig>("commercial_series_configure", { input: { company_id: owner.id, kind: row.kind, series_code: row.series_code, padding: row.padding } });
    },
    loadSeries,
  );

  async function load(kind: CommercialKind, status = "") {
    if (!m.company) return;
    const companyId = m.company.id;
    setLoading(true);
    const result = await quiet(
      () =>
        invoke<{ items: CommercialDocumentSummary[]; total: number }>("commercial_document_list", {
          filters: { company_id: companyId, kind, status: status || null, customer_id: null, year: null },
          // La lista de documentos no pagina en pantalla: se piden hasta 200 de una vez.
          pagination: { limit: 200, offset: 0 },
        }),
      null,
      (error) => (isMissingCommand(error) ? setAvailable(false) : toast(errorText(error), "err")),
    );
    if (result) {
      setItems(result.items);
      setTotal(result.total);
      setAvailable(true);
    }
    setLoading(false);
  }

  const open = action(
    null,
    (id: string) => {
      setCurrent(null);
      return invoke<CommercialDocument>("commercial_document_get", { id });
    },
    setCurrent,
  );

  const keep = async (doc: CommercialDocument) => {
    setCurrent(doc);
    await load(doc.kind);
  };

  /** Devuelve el documento guardado (o null) para que el editor pase de «nuevo» a su ficha. */
  async function saveDraft(input: CommercialDocumentInput) {
    try {
      const doc = await run(() => invoke<CommercialDocument>("commercial_document_save_draft", { input }), t("ok.documentoGuardado"));
      await keep(doc);
      return doc;
    } catch {
      return null;
    }
  }
  const send = action(t("ok.documentoEnviado"), (id: string) => invoke<CommercialDocument>("commercial_document_send", { id }), keep);
  const setStatus = action(
    t("ok.documentoEstado"),
    (id: string, status: CommercialStatus, reason: string | null) =>
      invoke<CommercialDocument>("commercial_document_set_status", { id, status, reason }),
    keep,
  );
  const derive = action(
    t("ok.documentoDerivado"),
    (id: string, targetKind: CommercialKind) => invoke<CommercialDocument>("commercial_document_derive", { id, targetKind }),
    keep,
  );
  const removeDraft = action(t("ok.documentoBorrado"), async (doc: CommercialDocumentSummary) => {
    await invoke("commercial_document_delete_draft", { id: doc.id });
    setCurrent(null);
    await load(doc.kind);
  });
  const savePdf = action(t("ok.pdf"), (id: string) =>
    invoke<{ target_path: string; sha256: string }>("commercial_document_pdf", { id, targetPath: m.takePath("pdf") }),
  );

  /** Uno o varios albaranes → borrador de factura, que se abre en el editor. */
  const toInvoiceDraft = action(
    t("ok.convertido"),
    (ids: string[]) => invoke<Invoice>("commercial_document_to_invoice_draft", { ids: need(ids.length ? ids : null, t("error.sinSeleccion")) }),
    async (invoice) => {
      await m.refreshData();
      go(href({ section: "facturas", id: invoice.id, action: "editar" }));
    },
  );

  return { items, total, loading, available, current, series, loadSeries, configureSeries, load, open, saveDraft, send, setStatus, derive, removeDraft, savePdf, toInvoiceDraft };
}

export type Documents = ReturnType<typeof useDocuments>;
