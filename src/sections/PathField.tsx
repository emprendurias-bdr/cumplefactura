/**
 * Ruta de una exportación (solo lectura) con «Elegir», que abre el diálogo nativo de guardado.
 * Lo usan las «Herramientas técnicas» de Verifactu, Avanzado y Copias.
 */
import { t } from "../i18n/es";
import type { PathKey } from "../types";
import { Button } from "../ui/Button";
import { Field, Input } from "../ui/Field";
import type { Model } from "../useCumpleFactura";

export function PathField({ m, label, path, ext }: { m: Model; label: string; path: PathKey; ext: string[] }) {
  return (
    <Field label={label}>
      {/* La etiqueta del Field apunta al <span>: el input lleva su propio nombre accesible. */}
      <span className="cf-row">
        <Input mono value={m.paths[path]} readOnly aria-label={label} />
        <Button size="sm" icon="folderOpen" onClick={() => void m.pickSavePath(label, path, ext)}>{t("comun.elegir")}</Button>
      </span>
    </Field>
  );
}
