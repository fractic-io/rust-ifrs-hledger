// Crate-internal.
// ---

pub(crate) mod custom_statements {
    pub(crate) mod cash_flow_statement_generator;
    mod utils;
}

pub(crate) mod derived_entries {
    pub(crate) mod close_entry_generator;
}

pub(crate) mod standard_accounts {
    pub(crate) mod core;
    pub(crate) mod vat;
}

pub(crate) mod standard_decorators {
    pub(crate) mod card_fx;
    pub(crate) mod payment_fee;
    pub(crate) mod vat_korea;
    pub(crate) mod withholding_tax;
}

// Short paths for the rest of the crate.
// ---

pub(crate) mod exports {
    pub(crate) mod standard_accounts {
        pub(crate) use crate::impl_ext::standard_accounts::core::*;
        pub(crate) use crate::impl_ext::standard_accounts::vat::*;
    }
}
