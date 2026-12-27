use crate::domain::class_list::ClassList;
use dioxus_core::{AttributeValue, IntoAttributeValue};

impl IntoAttributeValue for ClassList {
    fn into_value(self) -> AttributeValue {
        let text = String::from(self.text());
        AttributeValue::Text(text)
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::class_list::tests::fixture::class_list_factory;
    use dioxus_core::{AttributeValue, IntoAttributeValue};

    #[test]
    fn a_class_list_becomes_the_text_of_an_attribute() {
        let class_list = class_list_factory();

        let attribute = class_list.into_value();

        let text = String::from("header flex");
        let expectation = AttributeValue::Text(text);
        assert!(attribute == expectation);
    }
}
