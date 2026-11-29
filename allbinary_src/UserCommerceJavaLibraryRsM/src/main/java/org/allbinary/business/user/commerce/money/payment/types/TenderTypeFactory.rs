//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.business.user.commerce.money.payment.types
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::TenderType::TenderType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct TenderTypeFactory {
    pub CREDITCARD: Option<Rc<RefCell<TenderType>>>,
    pub CHECK: Option<Rc<RefCell<TenderType>>>,
    pub ACH: Option<Rc<RefCell<TenderType>>>,
}

pub static TenderTypeFactory_instance: crate::JavaStatic<Option<Rc<RefCell<TenderTypeFactory>>>> = crate::JavaStatic::new(|| TenderTypeFactory::new());

impl TenderTypeFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            CREDITCARD: None,
            CHECK: None,
            ACH: None,
        };
        this.CREDITCARD = TenderType::new(String::from("Credit Card"));
        this.CHECK = TenderType::new(String::from("Check"));
        this.ACH = TenderType::new(String::from("Ach"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TenderTypeFactory>>> {
        return TenderTypeFactory_instance.with(Clone::clone).clone();
    }
}

