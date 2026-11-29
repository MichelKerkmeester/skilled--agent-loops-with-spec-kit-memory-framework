// ───────────────────────────────────────────────────────────────────
// MODULE: better-sqlite3 Ambient Declaration
// ───────────────────────────────────────────────────────────────────

// better-sqlite3 ships no bundled types and @types/better-sqlite3 is not
// installed in this dependency root, so the status index would otherwise
// fall back to an implicit any. This declares only the surface the index
// calls, in the shape @types/better-sqlite3 uses (a class merged with a
// same-named namespace), the same way the deep-loop runtime declares it.

/** Declares the better-sqlite3 surface the status index calls. */
declare module 'better-sqlite3' {
  namespace Database {
    /** Holds the number of changed rows and the last inserted row id. */
    interface RunResult {
      readonly changes: number;
      readonly lastInsertRowid: number | bigint;
    }

    /** Describes a prepared statement that reads one row, reads all rows or runs a write. */
    interface Statement {
      get(...params: readonly unknown[]): unknown;
      all(...params: readonly unknown[]): unknown[];
      run(...params: readonly unknown[]): RunResult;
    }

    /** Holds the connection options the Database constructor accepts. */
    interface Options {
      readonly?: boolean;
      fileMustExist?: boolean;
      timeout?: number;
    }

    /** Describes a connection that prepares statements, runs pragmas and closes. */
    interface Database {
      pragma(source: string, options?: { simple?: boolean }): unknown;
      prepare(source: string): Statement;
      exec(source: string): Database;
      close(): Database;
      transaction<Fn extends (...args: never[]) => unknown>(fn: Fn): Fn;
    }
  }

  /** Opens a connection to the database file the constructor names. */
  class Database {
    constructor(filename: string, options?: Database.Options);
    pragma(source: string, options?: { simple?: boolean }): unknown;
    prepare(source: string): Database.Statement;
    exec(source: string): Database.Database;
    close(): Database.Database;
    transaction<Fn extends (...args: never[]) => unknown>(fn: Fn): Fn;
  }

  export = Database;
}
