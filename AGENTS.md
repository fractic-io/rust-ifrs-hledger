# fractic-ifrs-hledger

Generates IFRS-style hledger journals from company transaction CSVs: CSV
datasources → domain `FinancialRecords` (accounts, transactions, assertions,
end-of-year entries, cash-flow tracing tags) → a `ProcessUsecase` → the
hledger printer.

- `src/hdr/mod.rs` is the public interface: it lists every name a client can
  import, and `lib.rs` re-exports it at the crate root. Code can move behind
  it freely; a name added, renamed or removed there changes the interface.
- `README.md` is also the crate's rustdoc front page, and its examples run
  as doctests.
- The README's "Input" section describes the CSV columns, which the
  datasources in `src/impl/data/datasources/` read by position: a change to
  one changes the other.
- Accounting rules live in `domain/logic/*_processor.rs`, input parsing in
  `data/`, output formatting in `presentation/`; keep that separation for a
  new rule, CSV column or output section.
- What is built on the records goes in `src/impl_ext/`, not `src/impl/`: the
  standard accounts and decorators, and the generators that run `hledger` on
  a finished journal.
