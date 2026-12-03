//! A validation rule: the submitted value must be the key of a row.

use std::marker::PhantomData;

use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

use crate::model::Model;

/// A validation rule that passes when the submitted value is the key of one of a model's rows.
/// Make it with [`exists`].
pub struct Exists<T>(PhantomData<fn() -> T>);

/// A validation rule that passes when the submitted value is the key of one of a model's rows.
///
/// ```ignore
/// #[laravel::input]
/// pub struct StoreAddress {
///     #[validate(required, sashimi::exists::<Country>())]
///     country: String,
/// }
/// ```
///
/// A missing value passes; combine it with `required`. Keys are compared as text, so a model
/// whose key is a number is matched by `7` and by `"7"`.
pub fn exists<T: Model>() -> Exists<T> {
    Exists(PhantomData)
}

impl<T: Model> ValidationRule for Exists<T> {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let submitted = match field.value {
            None | Some(InputValue::Null) => return Ok(()),
            Some(InputValue::String(text)) => Some(text.as_str()),
            Some(InputValue::Number(number)) => Some(number.as_str()),
            Some(_) => None,
        };
        let is_a_key = submitted.is_some_and(|submitted| {
            T::all()
                .iter()
                .any(|row| row.key().to_string() == submitted)
        });

        if is_a_key {
            Ok(())
        } else {
            Err(field.reject("The selected :attribute is invalid."))
        }
    }
}
