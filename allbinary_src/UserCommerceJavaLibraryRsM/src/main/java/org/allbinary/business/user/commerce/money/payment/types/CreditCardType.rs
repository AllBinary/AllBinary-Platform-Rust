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

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct CreditCardType {
    pub name: String,
}

pub static CreditCardType_MAXLEN: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 19);

impl CreditCardType {
    

    pub fn new_struct(mut cardType: String) -> Self {
        let mut this = Self {
            name: String::new(),
        };
        this.name = cardType.clone();
        this
    }

    pub fn new(mut cardType: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(cardType))))
    }
    

    pub fn toString(&mut self) -> String {
        return self.name.clone();
    }
}

