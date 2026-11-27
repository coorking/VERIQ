/* tslint:disable */
/* eslint-disable */

/**
 * Calcule la cle publique (format non compresse, 65 octets) a partir de la cle secrete.
 */
export function cle_publique(cle_secrete: string): string;

/**
 * Fabrique une nouvelle cle secrete P-256 et la renvoie en texte hexadecimal.
 */
export function creer_cle(): string;

/**
 * Empreinte lisible d'une cle publique : 10 octets du SHA-256, en 5 groupes de 4 caracteres.
 */
export function empreinte(cle_pub: string): string;

/**
 * Signe un message (ECDSA P-256 avec SHA-256) ; renvoie la signature (64 octets) en hexadecimal.
 */
export function signer(cle_secrete: string, message: string): string;

/**
 * Verifie qu'une signature correspond bien a ce message et a cette cle publique.
 */
export function verifier(cle_pub: string, message: string, signature_hex: string): boolean;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly cle_publique: (a: number, b: number) => [number, number, number, number];
    readonly creer_cle: () => [number, number];
    readonly empreinte: (a: number, b: number) => [number, number, number, number];
    readonly signer: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly verifier: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number];
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
