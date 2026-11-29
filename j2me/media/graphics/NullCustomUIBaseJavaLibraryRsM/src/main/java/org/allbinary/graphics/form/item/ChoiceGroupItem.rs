// Generated Code Do Not Modify
// package org.allbinary.graphics.form.item
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ChoiceGroupItem {
}


impl ChoiceGroupItem {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
}
pub trait ChoiceGroupItemDyn: std::any::Any {
    fn as_ChoiceGroupItem(&self) -> &ChoiceGroupItem;
    fn as_ChoiceGroupItem_mut(&mut self) -> &mut ChoiceGroupItem;
}
impl ChoiceGroupItemDyn for ChoiceGroupItem {
    fn as_ChoiceGroupItem(&self) -> &ChoiceGroupItem { self }
    fn as_ChoiceGroupItem_mut(&mut self) -> &mut ChoiceGroupItem { self }
}


