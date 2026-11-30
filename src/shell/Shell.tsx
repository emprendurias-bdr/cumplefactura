/**
 * Shell (design.md §5.1): salto al contenido · TopBar · SideNav · <main> de hasta 1440 px · Toaster ·
 * aviso al cerrar con registros sin remitir (S4).
 * Atajos de teclado (design.md §9, apps de trabajo): Ctrl K paleta · N nueva factura · / buscar
 * facturas · Ctrl+Enter emitir (lo recoge el editor con el evento `cf:emitir`) · Esc cierra
 * diálogos (nativo). N y / no se disparan mientras se escribe en un campo.
 */
import { type ReactNode, useEffect, useState } from "react";
import { t } from "../i18n/es";
import { invoiceNumber } from "../lib/numberProposal";
import { href, type Route } from "../lib/routes";
import { Toaster } from "../ui/Toast";
import type { Model } from "../useCumpleFactura";
import type { Verifactu } from "../useVerifactu";
import { type Command, CommandPalette } from "./CommandPalette";
import { RemisionCierre } from "./RemisionChip";
import { SideNav } from "./SideNav";
import { TopBar } from "./TopBar";

const typing = (target: EventTarget | null) =>
  target instanceof HTMLElement && (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName));

export const SEARCH_ID = "cf-buscar-facturas";

function focusSearch() {
  location.hash = href({ section: "facturas" });
  // Tras cambiar el hash, la lista de facturas se pinta en el siguiente ciclo: antes no hay buscador.
  setTimeout(() => document.getElementById(SEARCH_ID)?.focus(), 0);
}

export function Shell({ m, vf, route, children }: { m: Model; vf: Verifactu; route: Route; children: ReactNode }) {
  const [palette, setPalette] = useState(false);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setPalette(true);
      } else if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
        dispatchEvent(new Event("cf:emitir"));
      } else if (!event.ctrlKey && !event.metaKey && !event.altKey && !typing(event.target) && !document.querySelector("dialog[open]")) {
        // N y / son letras: no se roban mientras se escribe ni con un diálogo abierto.
        if (event.key === "n" || event.key === "N") {
          event.preventDefault();
          location.hash = href({ section: "facturas", id: "nueva" });
        } else if (event.key === "/") {
          event.preventDefault();
          focusSearch();
        }
      }
    }
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    document.getElementById("contenido")?.scrollTo?.(0, 0);
    scrollTo(0, 0);
  }, [route.section, route.tab, route.id]);

  const customerName = (id: string) => m.customers.find((item) => item.id === id)?.display_name ?? "";
  const commands: Command[] = [
    { id: "nueva", label: t("acciones.nuevaFactura"), hint: "N", hash: href({ section: "facturas", id: "nueva" }) },
    { id: "nuevo-cliente", label: t("acciones.nuevoCliente"), hash: href({ section: "clientes", id: "nuevo" }) },
    { id: "nuevo-producto", label: t("acciones.nuevoProducto"), hash: href({ section: "productos", id: "nuevo" }) },
    { id: "nuevo-presupuesto", label: t("acciones.nuevoPresupuesto"), hash: href({ section: "documentos", tab: "presupuestos", id: "nuevo" }) },
    ...(["facturas", "documentos", "recurrentes", "clientes", "productos", "verifactu", "ajustes"] as const).map((section) => ({
      id: section,
      label: t(`nav.${section}`),
      hint: t("paleta.pantalla"),
      hash: href({ section }),
    })),
    ...(["series", "fiscalidad", "certificado", "copias", "avanzado"] as const).map((tab) => ({
      id: `ajustes-${tab}`,
      label: `${t("nav.ajustes")} › ${t(`ajustes.${tab}`)}`,
      hash: href({ section: "ajustes", tab }),
    })),
    ...m.invoices.map((item) => ({
      id: item.id,
      label: `${invoiceNumber(item) ?? t("estado.borrador")} · ${customerName(item.customer_id)}`,
      hint: t("paleta.factura"),
      hash: href({ section: "facturas", id: item.id }),
    })),
  ];

  return (
    <div className="bdr-app">
      <a className="cf-skip" href="#contenido">
        {t("app.saltar")}
      </a>
      <TopBar m={m} vf={vf} onSearch={() => setPalette(true)} />
      <div className="bdr-body">
        <SideNav active={route.section} />
        <main className="bdr-main" id="contenido" tabIndex={-1}>
          {children}
        </main>
      </div>
      <CommandPalette open={palette} commands={commands} onClose={() => setPalette(false)} />
      <RemisionCierre vf={vf} />
      <Toaster />
    </div>
  );
}
