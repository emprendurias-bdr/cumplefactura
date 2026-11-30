/**
 * Abre y cierra un <dialog> nativo siguiendo `open` (showModal da Esc y foco atrapado del
 * navegador). `onOpen` reinicia el estado del diálogo cada vez que se abre.
 */
import { useEffect, useRef } from "react";

export function useDialog(open: boolean, onOpen: () => void) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    if (open && !dialog.open) {
      onOpen();
      dialog.showModal();
    }
    if (!open && dialog.open) dialog.close();
  }, [open]);
  return ref;
}
