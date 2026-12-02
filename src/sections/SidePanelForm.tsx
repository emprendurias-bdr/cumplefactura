/**
 * Lista + formulario lateral de 420 px (Clientes, Productos): `#/x/nuevo` abre el formulario vacío
 * y `#/x/:id` el de esa fila. Guardar vuelve a la lista solo si Rust lo aceptó.
 */
import { type FormEvent, type ReactNode, useEffect } from "react";
import { t } from "../i18n/es";
import { isNew } from "../lib/routes";
import { go } from "../shell/useRoute";
import { Button } from "../ui/Button";
import { Card } from "../ui/Card";

/** Sincroniza el formulario con la ruta; devuelve si el panel está abierto. */
export function useRouteRecord(id: string | null, count: number, onNew: () => void, onSelect: (id: string) => void) {
  useEffect(() => {
    if (isNew(id)) onNew();
  }, [id]);
  // Separado: al guardar uno nuevo la lista crece y no debe vaciar otra vez el formulario.
  useEffect(() => {
    if (id && !isNew(id)) onSelect(id);
  }, [id, count]);
  return id !== null;
}

/** «Nuevo …» del hero: acción principal salvo con el panel abierto (entonces lo es «Guardar»). */
export function NewRecordLink({ editing, href, children }: { editing: boolean; href: string; children: ReactNode }) {
  return <a className={editing ? "bdr-btn bdr-btn--secondary" : "bdr-btn bdr-btn--primary"} href={href}>{children}</a>;
}

type Props = {
  title: ReactNode;
  /** El `action` del modelo: true si se guardó. */
  save: (event: FormEvent) => Promise<boolean>;
  back: string;
  submit: string;
  submitDisabled?: boolean;
  children: ReactNode;
};

export function SidePanelForm({ title, save, back, submit, submitDisabled, children }: Props) {
  return (
    <Card title={title} className="cf-sidepanel">
      <form className="cf-form-grid cf-form-grid--panel" onSubmit={async (e) => { if (await save(e)) go(back); }}>
        {children}
        <div className="cf-row cf-end cf-wide">
          <a className="bdr-btn bdr-btn--ghost" href={back}>{t("comun.cancelar")}</a>
          <Button type="submit" variant="primary" disabled={submitDisabled}>{submit}</Button>
        </div>
      </form>
    </Card>
  );
}
