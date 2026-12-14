use super::fptr10_bindings::{Fptr10Library, LIBFPTR_PARAM_DOCUMENT_CLOSED, LIBFPTR_PARAM_DOCUMENT_PRINTED};

pub trait DocumentDriver {
    fn state(&self) -> Result<(bool, bool), String>;
    fn cancel(&self) -> Result<(), String>;
    fn continue_print(&self) -> Result<(), String>;
}

impl DocumentDriver for Fptr10Library {
    fn state(&self) -> Result<(bool, bool), String> {
        self.check_document_closed()?;
        Ok((self.get_param_bool(LIBFPTR_PARAM_DOCUMENT_CLOSED)?,
            self.get_param_bool(LIBFPTR_PARAM_DOCUMENT_PRINTED)?))
    }
    fn cancel(&self) -> Result<(), String> { self.cancel_receipt() }
    fn continue_print(&self) -> Result<(), String> { self.continue_print() }
}

pub fn recover(driver: &impl DocumentDriver) -> Result<(), String> {
    let (closed, printed) = driver.state().map_err(|e|
        format!("Не удалось проверить документ; повторно не пробивайте чек: {}", e))?;
    if !closed {
        driver.cancel().map_err(|e| format!("Не удалось отменить незавершённый чек: {}", e))?;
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
        driver.cancel()?;
        return Err("Документ не закрыт; незавершённый чек отменён".into());
    }
    if !printed {
        driver.continue_print().map_err(|e|
            format!("Документ фискализирован, но не допечатан; повторно не пробивайте чек: {}", e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Fake {
        state: Result<(bool, bool), String>,
        cancelled: Cell<bool>,
        continued: Cell<bool>,
        paper_error: bool,
    }
    impl Fake {
        fn new(state: Result<(bool, bool), String>) -> Self {
            Self { state, cancelled: Cell::new(false), continued: Cell::new(false), paper_error: false }
        }
    }
    impl DocumentDriver for Fake {
        fn state(&self) -> Result<(bool, bool), String> { self.state.clone() }
        fn cancel(&self) -> Result<(), String> { self.cancelled.set(true); Ok(()) }
        fn continue_print(&self) -> Result<(), String> {
            self.continued.set(true);
            if self.paper_error { Err("Нет бумаги".into()) } else { Ok(()) }
        }
    }
    #[test]
    fn unfinished_receipt_is_cancelled_before_z_report() {
        let driver = Fake::new(Ok((false, false)));
        recover(&driver).unwrap();
        assert!(driver.cancelled.get());
        assert!(!driver.continued.get());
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
}
