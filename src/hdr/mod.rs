//! The crate's public interface. Every name a client imports is listed here
//! and reached at the crate root.

// The util.
pub use crate::util::{IfrsHledgerUtil, Ledger};

// Entities.
pub use crate::domain::entities::account::{
    asset, asset_tl, equity, equity_tl, expense, expense_tl, income, income_tl, liability,
    liability_tl, Account, AssetAccount, AssetClassification, EquityAccount, EquityClassification,
    ExpenseAccount, ExpenseClassification, IncomeAccount, IncomeClassification, LiabilityAccount,
    LiabilityClassification,
};
pub use crate::domain::entities::annotation::Annotation;
pub use crate::domain::entities::assertion::Assertion;
pub use crate::domain::entities::assertion_spec::AssertionSpec;
pub use crate::domain::entities::cashflow_tracing_tag::CashflowTracingTag;
pub use crate::domain::entities::command::{CloseLogic, CommandLogic, CommandSpecId};
pub use crate::domain::entities::decorator_logic::DecoratorLogic;
pub use crate::domain::entities::end_of_year_entry::EndOfYearEntry;
pub use crate::domain::entities::financial_records::{FinancialRecords, NotesToFinancialRecords};
pub use crate::domain::entities::handlers::{
    AssetHandler, CashHandler, CommodityHandler, DecoratorHandler, ExpenseHandler, Handlers,
    IncomeHandler, MacroContext, MacroHandler, PayeeHandler, ReimbursableEntityHandler,
    ShareholderHandler,
};
pub use crate::domain::entities::transaction::{Transaction, TransactionLabel, TransactionPosting};
pub use crate::domain::entities::transaction_spec::{
    AccountingLogic, BackingAccount, CommonStockWhileUnpaid, DecoratedTransactionSpec,
    ShareIssuanceCostBookTo, TransactionSpecId,
};
pub use crate::domain::logic::spec_processor::UnreimbursedEntry;
pub use crate::presentation::utils::format_amount;

// Statements and entries derived from the records.
pub use crate::impl_ext::custom_statements::cash_flow_statement_generator::{
    CashFlowStatementGenerator, IntoCurrency,
};
pub use crate::impl_ext::derived_entries::close_entry_generator::{
    CloseEntry, CloseEntryGenerator,
};

// The standard accounts and decorators.
pub use crate::impl_ext::standard_accounts::core::{
    DISCOUNT_ON_STOCK_ISSUANCE, FOREIGN_TRANSACTION_FEE, FOREIGN_WITHHOLDING_TAX, PAYMENT_FEES,
    PREPAID_SHARE_ISSUANCE_COSTS, REALIZED_FX_GAIN, REALIZED_FX_LOSS, RETAINED_EARNINGS,
    SHARE_ISSUANCE_COSTS_PAYABLE, UNPAID_SHARE_CAPITAL_AS_ASSET, UNPAID_SHARE_CAPITAL_AS_EQUITY,
};
pub use crate::impl_ext::standard_accounts::vat::{
    VAT_PAYABLE, VAT_PENDING_RECEIPT, VAT_RECEIVABLE, VAT_REFUND_GAIN, VAT_REFUND_LOSS,
};
pub use crate::impl_ext::standard_decorators::card_fx::StandardDecoratorCardFx;
pub use crate::impl_ext::standard_decorators::payment_fee::StandardDecoratorPaymentFee;
pub use crate::impl_ext::standard_decorators::vat_korea::StandardDecoratorVatKorea;
pub use crate::impl_ext::standard_decorators::withholding_tax::StandardDecoratorWithholdingTax;

// Errors.
pub use crate::errors::{
    ClearVatInvalidBackingAccount, CommonStockCannotBePrepaid, HledgerCloseInvalidResponse,
    HledgerCommandFailed, HledgerInvalidPath, HledgerQueryInvalidResponse, InvalidAccountingAmount,
    InvalidArgumentsForAccountingLogic, InvalidCashFlowStatementPeriods, InvalidCsv,
    InvalidCsvContent, InvalidIsoCurrencyCode, InvalidIsoDate, InvalidRon, NoAccountsToClose,
    NoTransactionsToReimburse, NonAmortizableAsset, ReadError, ReimbursementTracingError,
    UnexpectedNegativeValue, UnexpectedPartialReimbursement, UnexpectedPositiveValue,
    UnreplacedPlaceholdersRemain, VariableExpenseDoubleInit, VariableExpenseInvalidPaymentDate,
    VariableExpenseNoInit, VariableExpenseNotEnoughHistoricalData,
};
