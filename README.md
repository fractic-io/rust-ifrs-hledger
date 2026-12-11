# fractic-ifrs-hledger

Generates an [hledger](https://hledger.org) journal from two CSV files of a
company's records: its transactions, each naming the accounting logic to
apply to it, and its cash balances. From a journal it also generates a cash
flow statement and the entry that closes a year.

The output is not accounting or tax advice, and it comes without guarantees.

## Use

```rust
use fractic_ifrs_hledger::{
    asset, expense, AssetAccount, AssetClassification, CashHandler, ExpenseAccount,
    ExpenseClassification, ExpenseHandler, IfrsHledgerUtil,
};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
enum Expense {
    Hosting,
    Legal,
}

impl ExpenseHandler for Expense {
    fn account(&self) -> ExpenseAccount {
        match self {
            Expense::Hosting => expense("Hosting", ExpenseClassification::CloudServicesExpenses),
            Expense::Legal => expense("Legal", ExpenseClassification::GeneralAdministrativeExpenses),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
enum Cash {
    Bank,
}

impl CashHandler for Cash {
    fn account(&self) -> AssetAccount {
        asset("Bank", AssetClassification::CashAndCashEquivalents)
    }
}

const TRANSACTIONS: &str = "\
Accrual,Until,Payment,Logic,Decorators,Payee,Description,Amount,Commodity,Backing account,Notes
2025-01-10,,2025-01-10,ImmaterialIncome(()),,(),Bank interest,100.00,(),Cash(Bank),
2025-01-15,,2025-01-15,SimpleExpense(Hosting),,(),Server rental,(12.50),(),Cash(Bank),
";
const BALANCES: &str = "\
Account,Date,Balance,Commodity
Bank,2025-01-31,87.50,()
";

# futures::executor::block_on(async {
let util = IfrsHledgerUtil::<(), (), Expense, Cash>::new();
let (records, notes, ledger) = util.from_string(TRANSACTIONS, BALANCES).await?;
assert_eq!(records.transactions.len(), 2);
assert!(ledger.contains("Server rental"));
# Ok::<(), fractic_server_error::ServerError>(())
# }).unwrap();
```

`from_string` and `from_file` return the `FinancialRecords` (the
transactions and balance assertions derived from the files), the
`NotesToFinancialRecords` (notes on the accounting treatment that was
applied) and the journal as a string.

### Handlers

The cells of the CSV files that name an account, a payee, a currency or a
decorator are [RON](https://docs.rs/ron) values of types the client defines.
Each type implements a handler trait, which says what the value stands for.
`IfrsHledgerUtil` takes the handler types as type parameters, in this order:

| Parameter | Trait | Its values name |
| --- | --- | --- |
| `A` | `AssetHandler` | an asset that is capitalised or amortised |
| `I` | `IncomeHandler` | an income account |
| `E` | `ExpenseHandler` | an expense account |
| `C` | `CashHandler` | a cash account |
| `S` | `ShareholderHandler` | a shareholder |
| `R` | `ReimbursableEntityHandler` | someone who pays for the company and is reimbursed |
| `D` | `DecoratorHandler` | a decorator (below) |
| `M` | `CommodityHandler` | a currency, by its ISO 4217 code |
| `P` | `PayeeHandler` | a payee |
| `F` | `MacroHandler` | a correction, which it compiles into journal text |

Every parameter defaults to `()`, which implements every handler: an account
without a name of its own, the currency USD, an empty payee name. A client
therefore implements only the handlers it uses, and writes `()` in the cells
of the others. `()` as a decorator or a correction fails with
`NotImplementedError`.

### Input

Both files start with a header line, which is skipped. Columns are read by
position. A date is written `YYYY-MM-DD`. An amount may have thousands
separators, and is negative when written in parentheses. An error in a cell
names the line.

The transactions file has these columns:

| Column | Content |
| --- | --- |
| 1 | The accrual date, or the start of the accrual period. |
| 2 | The end of the accrual period, or empty. |
| 3 | The payment date. |
| 4 | The accounting logic: a variant of `AccountingLogic` over the handler values, such as `SimpleExpense(Hosting)`. |
| 5 | The decorators: values of the decorator handler, separated by commas, or empty. |
| 6 | The payee: a value of the payee handler. |
| 7 | The description. |
| 8 | The amount: negative for what the company pays, positive for what it receives. |
| 9 | The currency: a value of the commodity handler. |
| 10 | The backing account, a variant of `BackingAccount`: `Cash(..)`, `Reimburse(..)` or `ContributedSurplus(..)`. |
| 11 | Notes, one per line, which are added to the notes of the records. |

An empty row and a row whose first cell starts with `;` are skipped. A row
whose first cell starts with `:` is a command, which makes an end-of-year
entry. It has its date in column 3, a variant of `CommandLogic` in column 4
(`Close(Retain)`, or `Correction(..)` with a value of the macro handler), its
arguments in column 5 separated by commas, and optionally a description, an
amount, a currency and notes in the columns a transaction has them in.

The balances file has four columns: a value of the cash handler, a date, the
balance of that account on that date and the currency. Each row becomes a
balance assertion in the journal.

### Decorators

A decorator changes a transaction before its accounting logic is applied,
and can add transactions of its own. `DecoratorHandler::logic` returns the
`DecoratorLogic` for a value in the decorators column. The crate has four:
`StandardDecoratorPaymentFee`, `StandardDecoratorCardFx` (which looks up
exchange rates through `fractic-currency-conversion` and so takes an API key
and a cache directory), `StandardDecoratorVatKorea` and
`StandardDecoratorWithholdingTax`. They post to the accounts the crate
declares as statics, such as `PAYMENT_FEES` and `VAT_RECEIVABLE`.

### Statements from a journal

`CashFlowStatementGenerator` and `CloseEntryGenerator` work on a journal
file on disk and run the `hledger` program, which must be installed.

```rust,no_run
use fractic_ifrs_hledger::{CashFlowStatementGenerator, CloseEntryGenerator};

# fn example() -> Result<(), fractic_server_error::ServerError> {
let statement =
    CashFlowStatementGenerator::new("company.journal", ["2024", "2025"], "USD")?.generate()?;
let close = CloseEntryGenerator::new("company.journal", 2025)?.generate()?;
println!("{statement}\n{close}");
# Ok(())
# }
```

The periods are hledger period expressions, one column of the statement
each. A `CloseEntry` holds what the `Close(Retain)` command row of that year
needs: its `tag` goes in the arguments column, and its `total_amount` in the
amount column.

## Status

Beta. The interface is the crate root: every public name is imported as
`fractic_ifrs_hledger::<Name>`. It can still change between versions.
