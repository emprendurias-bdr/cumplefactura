/**
 * Paginación de listas de Rust: «Anterior» · «Página n» · «Siguiente». Sin total: hay página
 * siguiente mientras la actual venga llena (`count` = filas recibidas, `PAGE_SIZE` por página).
 */
import { t } from "../i18n/es";
import { PAGE_SIZE } from "../types";
import { Button } from "./Button";

export function Pager({ page, count, onPage }: { page: number; count: number; onPage: (page: number) => void }) {
  return (
    <>
      <Button size="sm" variant="ghost" disabled={page === 0} onClick={() => onPage(page - 1)}>
        {t("comun.anterior")}
      </Button>
      <span className="m bdr-small">{t("comun.pagina", { n: page + 1 })}</span>
      <Button size="sm" variant="ghost" disabled={count < PAGE_SIZE} onClick={() => onPage(page + 1)}>
        {t("comun.siguiente")}
      </Button>
    </>
  );
}
