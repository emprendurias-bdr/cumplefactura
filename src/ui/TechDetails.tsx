/**
 * «Herramientas técnicas»: bloque plegado (<details> nativo) con rutas, ids y huellas. Lo técnico
 * solo aparece aquí dentro (regla de estados honestos).
 */
import type { ReactNode } from "react";
import { t } from "../i18n/es";

export function TechDetails({ children }: { children: ReactNode }) {
  return (
    <details className="cf-tech bdr-card">
      <summary className="bdr-h2">{t("tecnico.titulo")}</summary>
      {children}
    </details>
  );
}
