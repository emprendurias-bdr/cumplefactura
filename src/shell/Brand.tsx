/**
 * Marca de la barra superior: BDR. · icono · CumpleFactura. Con `home` la marca es un enlace al
 * inicio; en el primer arranque no hay adónde ir y es solo texto.
 */
import { Icon } from "../components/Icon";
import { t } from "../i18n/es";

export function Brand({ home }: { home?: string }) {
  return (
    <>
      {home ? (
        <a className="bdr-brand" href={home} aria-label={t("app.inicio")}>
          BDR<span>.</span>
        </a>
      ) : (
        <span className="bdr-brand">BDR<span>.</span></span>
      )}
      <span className="bdr-sep" />
      <span className="bdr-appicon" aria-hidden="true">
        <Icon name="receipt" size={15} />
      </span>
      <span className="bdr-appname">CumpleFactura</span>
    </>
  );
}
