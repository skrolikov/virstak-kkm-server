use super::fptr10_bindings::{Fptr10Library, LIBFPTR_PARAM_DOCUMENT_CLOSED, LIBFPTR_PARAM_DOCUMENT_PRINTED};

pub trait DocumentDriver {
    fn state(&self) -> Result<(bool, bool), String>;
    fn cancel(&self) -> Result<(), String>;
    fn continue_print(&self) -> Result<(), String>;
    fn reset_error(&self);
}

fn cancel_unfinished(driver: &impl DocumentDriver) -> Result<(), String> {
    match driver.cancel() {
        Ok(()) => Ok(()),
        // ATOL reports 81 when the document was already closed between the
        // state query and cancel. That is an idempotent outcome: do not let a
        // stale document state prevent the caller from issuing the Z report.
        Err(error) if error.contains("error 81:") || error.to_lowercase().contains("документ закрыт") => {
            // libfptr keeps the last error until reset. Clear the expected 81
            // so the next set_param/report call is not rejected using it.
            driver.reset_error();
            Ok(())
        }
        Err(error) => Err(error),
    }
}

impl DocumentDriver for Fptr10Library {
    fn state(&self) -> Result<(bool, bool), String> {
        self.check_document_closed()?;
        Ok((self.get_param_bool(LIBFPTR_PARAM_DOCUMENT_CLOSED)?,
            self.get_param_bool(LIBFPTR_PARAM_DOCUMENT_PRINTED)?))
    }
    fn cancel(&self) -> Result<(), String> { self.cancel_receipt() }
    fn continue_print(&self) -> Result<(), String> { self.continue_print() }
    fn reset_error(&self) { self.reset_error() }
}

pub fn recover(driver: &impl DocumentDriver) -> Result<(), String> {
    let (closed, printed) = driver.state().map_err(|e|
        format!("Не удалось проверить документ; повторно не пробивайте чек: {}", e))?;
    if !closed {
        cancel_unfinished(driver).map_err(|e| format!("Не удалось отменить незавершённый чек: {}", e))?;
    } else if !printed {
        driver.continue_print().map_err(|e|
            format!("Документ фискализирован, но не допечатан; повторно не пробивайте чек: {}", e))?;
    }
    Ok(())
}

pub fn finish(driver: &impl DocumentDriver) -> Result<(), String> {
    let (closed, printed) = driver.state().map_err(|e|
        format!("Не удалось подтвердить закрытие документа; повторно не пробивайте чек: {}", e))?;
    if !closed {
        cancel_unfinished(driver)?;
        return Err("Документ не закрыт; незавершённый чек отменён".into());
    }
    if !printed {
        driver.continue_print().map_err(|e|
            format!("Документ фискализирован, но не допечатан; повторно не пробивайте чек: {}", e))?;
    }
    Ok(())
}

// Only error 82 proves this open attempt did not create a new receipt.
// A closed document can belong to the previous sale: never refiscalize it.
pub fn open_receipt(driver: &impl DocumentDriver, mut open: impl FnMut() -> Result<(), String>) -> Result<(), String> {
    match open() {
        Ok(()) => Ok(()),
        Err(error) if error.contains("error 82:") => {
            let (closed, printed) = driver.state().map_err(|e|
                format!("{}; Не удалось проверить предыдущий документ; повторно не пробивайте чек: {}", error, e))?;
            if closed {
                if !printed {
                    driver.continue_print().map_err(|e|
                        format!("Предыдущий документ фискализирован; не удалось допечатать: {}; повторно не пробивайте чек", e))?;
                }
                return Err("Предыдущий документ уже фискализирован. Проверьте его перед повторным пробитием продажи".into());
            }
            cancel_unfinished(driver).map_err(|e| format!("{}; Не удалось отменить незавершённый чек: {}", error, e))?;
            open().map_err(|e| format!("Незавершённый чек отменён, но новый чек не открылся: {}", e))
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Fake {
        state: Result<(bool, bool), String>,
        cancelled: Cell<bool>,
        continued: Cell<bool>,
        error_reset: Cell<bool>,
        paper_error: bool,
    }
    impl Fake {
        fn new(state: Result<(bool, bool), String>) -> Self {
            Self { state, cancelled: Cell::new(false), continued: Cell::new(false), error_reset: Cell::new(false), paper_error: false }
        }
    }
    impl DocumentDriver for Fake {
        fn state(&self) -> Result<(bool, bool), String> { self.state.clone() }
        fn cancel(&self) -> Result<(), String> { self.cancelled.set(true); Ok(()) }
        fn continue_print(&self) -> Result<(), String> {
            self.continued.set(true);
            if self.paper_error { Err("Нет бумаги".into()) } else { Ok(()) }
        }
        fn reset_error(&self) { self.error_reset.set(true); }
    }
    #[test]
    fn unfinished_receipt_is_cancelled_before_z_report() {
        let driver = Fake::new(Ok((false, false)));
        recover(&driver).unwrap();
        assert!(driver.cancelled.get());
        assert!(!driver.continued.get());
    }
    #[test]
    fn already_closed_document_error_is_cleared_before_z_report_setup() {
        struct ClosedDuringCancel(Fake);
        impl DocumentDriver for ClosedDuringCancel {
            fn state(&self) -> Result<(bool, bool), String> { Ok((false, false)) }
            fn cancel(&self) -> Result<(), String> { Err("Atol driver error 81: Документ закрыт - операция невозможна".into()) }
            fn continue_print(&self) -> Result<(), String> { Ok(()) }
            fn reset_error(&self) { self.0.reset_error(); }
        }

        let driver = ClosedDuringCancel(Fake::new(Ok((false, false))));
        recover(&driver).unwrap();
        assert!(driver.0.error_reset.get());
    }
    #[test]
    fn fiscalized_receipt_is_only_reprinted() {
        let driver = Fake::new(Ok((true, false)));
        finish(&driver).unwrap();
        assert!(!driver.cancelled.get());
        assert!(driver.continued.get());
    }
    #[test]
    fn unknown_state_never_cancels_or_reprints() {
        let driver = Fake::new(Err("Нет связи".into()));
        assert!(recover(&driver).is_err());
        assert!(!driver.cancelled.get());
        assert!(!driver.continued.get());
    }
    #[test]
    fn unfinished_document_is_not_reported_as_success() {
        let driver = Fake::new(Ok((false, false)));
        assert!(finish(&driver).is_err());
        assert!(driver.cancelled.get());
    }
    #[test]
    fn paper_failure_preserves_fiscal_document_and_warns_about_duplicates() {
        let mut driver = Fake::new(Ok((true, false)));
        driver.paper_error = true;
        assert!(finish(&driver).unwrap_err().contains("повторно не пробивайте"));
        assert!(!driver.cancelled.get());
    }
    #[test]
    fn completed_document_is_left_alone() {
        let driver = Fake::new(Ok((true, true)));
        recover(&driver).unwrap();
        finish(&driver).unwrap();
        assert!(!driver.cancelled.get());
        assert!(!driver.continued.get());
    }

    #[test]
    fn sale_cancels_open_document_and_retries_open_once() {
        let driver = Fake::new(Ok((false, false)));
        let mut attempts = 0;
        open_receipt(&driver, || {
            attempts += 1;
            if attempts == 1 { Err("Atol driver error 82: Документ открыт".into()) }
            else { assert!(driver.cancelled.get()); Ok(()) }
        }).unwrap();
        assert_eq!(attempts, 2);
    }

    #[test]
    fn sale_never_reopens_fiscalized_document() {
        let driver = Fake::new(Ok((true, false)));
        let mut attempts = 0;
        assert!(open_receipt(&driver, || { attempts += 1; Err("Atol driver error 82: Документ открыт".into()) }).is_err());
        assert_eq!(attempts, 1);
        assert!(!driver.cancelled.get());
        assert!(driver.continued.get());
    }

    #[test]
    fn sale_does_not_retry_unknown_state_or_other_errors() {
        for (state, error) in [(Err("Нет связи".into()), "Atol driver error 82: Документ открыт"),
            (Ok((false, false)), "Atol driver error 2: Нет связи")] {
            let driver = Fake::new(state);
            let mut attempts = 0;
            assert!(open_receipt(&driver, || { attempts += 1; Err(error.into()) }).is_err());
            assert_eq!(attempts, 1);
            assert!(!driver.cancelled.get());
        }
    }

    #[test]
    fn sale_does_not_loop_when_open_still_fails() {
        let driver = Fake::new(Ok((false, false)));
        let mut attempts = 0;
        assert!(open_receipt(&driver, || { attempts += 1; Err("Atol driver error 82: Документ открыт".into()) }).is_err());
        assert_eq!(attempts, 2);
    }
}
