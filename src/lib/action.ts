/**
 * Patrón de los hooks de dominio: `action(mensajeOk, llamada, alTerminar)` devuelve un manejador que
 * llama a Rust, avisa con un toast (ok con `mensajeOk`, error traducido por `errorText`) y ejecuta
 * `alTerminar`. Así no se repite try/catch en cada botón.
 */
import type { FormEvent } from "react";
import { errorText } from "../i18n/es";
import { toast } from "../ui/Toast";

/** Lanza un error con `message` si falta `value`; el toast lo muestra. */
export function need<T>(value: T | null | undefined, message: string): T {
  if (value === null || value === undefined) throw new Error(message);
  return value;
}

/** Llama, avisa con toast y relanza; compartido por los hooks de dominio. */
export async function run<T>(call: () => Promise<T>, done?: string | null): Promise<T> {
  try {
    const result = await call();
    if (done) toast(done, "ok");
    return result;
  } catch (error) {
    toast(errorText(error), "err");
    throw error;
  }
}

/** Manejador de formulario: `run` + `onDone`; el error ya quedó en el toast. */
export function action<A extends unknown[], T>(
  done: string | null,
  call: (...args: A) => Promise<T>,
  onDone?: (result: T) => void | Promise<void>,
) {
  // Como manejador de formulario recibe el evento (se ignora); si no, los argumentos de `call`.
  return async (...args: A | [FormEvent]) => {
    const first = args[0];
    const isEvent = Boolean(first && typeof first === "object" && "preventDefault" in first);
    if (isEvent) (first as FormEvent).preventDefault();
    try {
      const result = await run(() => call(...((isEvent ? [] : args) as A)), done);
      await onDone?.(result);
      return true;
    } catch {
      return false;
    }
  };
}
