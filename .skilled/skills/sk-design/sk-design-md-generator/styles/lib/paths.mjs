// Single source of truth for styles-library filesystem paths.
//
// Every root and manifest location the engine and harness resolve by
// default is defined here so the physical layout can move without editing the
// modules that consume it: callers still pass explicit overrides, and only the
// defaults below change when the tree is restructured or the manifests renamed.
// Restructuring the tree or renaming a manifest changes only the defaults
// below; the retrieval behaviour stays byte-identical.

import path from 'node:path';
import { fileURLToPath } from 'node:url';

const LIB_DIR = path.dirname(fileURLToPath(import.meta.url));

// Corpus + bundle roots. Bundles live directly under library/ so the corpus is
// isolated from the engine, tests, and tooling that share the styles root.
export const STYLES_ROOT = path.resolve(LIB_DIR, '..');
export const BUNDLE_ROOT = path.join(STYLES_ROOT, 'library');

// Manifest filenames.
export const CRAWL_MANIFEST_FILENAME = 'crawl-manifest.json';
export const RETRIEVAL_MANIFEST_FILENAME = 'retrieval-manifest.json';

// Default manifest locations. Both manifests sit in the corpus root beside the
// bundles they describe; the bundle scan reads directories only, so neither
// file is mistaken for a style.
export const CRAWL_MANIFEST_PATH = path.join(BUNDLE_ROOT, CRAWL_MANIFEST_FILENAME);
export const RETRIEVAL_MANIFEST_PATH = path.join(BUNDLE_ROOT, RETRIEVAL_MANIFEST_FILENAME);
