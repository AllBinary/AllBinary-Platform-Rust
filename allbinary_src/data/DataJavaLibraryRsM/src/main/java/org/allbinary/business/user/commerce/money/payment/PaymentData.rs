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
// package org.allbinary.business.user.commerce.money.payment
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

pub struct PaymentData {
}

pub static PaymentData_MIN: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 4);
pub static PaymentData_MAX: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 19);
pub static PaymentData_ADDNEW: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Add New Payment"));
pub static PaymentData_VIEW: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("View Payment"));
pub static PaymentData_SELECT: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Select Payment"));
pub static PaymentData_CHANGE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Change Payment"));
pub static PaymentData_PAYMENT: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT"));
pub static PaymentData_METHOD: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_METHOD"));
pub static PaymentData_ID: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_ID"));
pub static PaymentData_NUMBER: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_NUMBER"));
pub static PaymentData_NAME: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_NAME"));
pub static PaymentData_TYPE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_TYPE"));
pub static PaymentData_EXPIRATION: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_EXPIRATION"));
pub static PaymentData_TENDERTYPE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_TENDERTYPE"));
pub static PaymentData_TRANSACTIONTYPE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_TRANSACTIONTYPE"));
pub static PaymentData_ABA: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_ABA"));
pub static PaymentData_ACCOUNT: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_ACCOUNT"));
pub static PaymentData_ACCOUNTTYPE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_ACCOUNTTYPE"));
pub static PaymentData_AUTHORIZATIONCODE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_AUTHORIZATIONCODE"));
pub static PaymentData_CHECKNUMBER: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_CHECKNUMBER"));
pub static PaymentData_CHECKTYPE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_CHECKTYPE"));
pub static PaymentData_DRIVERSLICENSE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_DRIVERSLICENSE"));
pub static PaymentData_MAGNETICINKCHECKREADER: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("PAYMENT_MAGNETICINKCHECKREADER"));

impl PaymentData {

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

