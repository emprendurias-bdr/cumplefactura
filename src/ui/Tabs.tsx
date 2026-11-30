/**
 * Pestañas de subsección (Ajustes, Documentos): enlaces por hash en un <nav>; la activa lleva
 * `aria-current="page"`. Sin estado: la pestaña sale de la ruta.
 */
type Props<T extends string> = { label: string; items: readonly T[]; current: T; href: (item: T) => string; text: (item: T) => string };

export function Tabs<T extends string>({ label, items, current, href, text }: Props<T>) {
  return (
    <nav className="cf-tabs" aria-label={label}>
      {items.map((item) => (
        <a key={item} href={href(item)} aria-current={item === current ? "page" : undefined}>
          {text(item)}
        </a>
      ))}
    </nav>
  );
}
