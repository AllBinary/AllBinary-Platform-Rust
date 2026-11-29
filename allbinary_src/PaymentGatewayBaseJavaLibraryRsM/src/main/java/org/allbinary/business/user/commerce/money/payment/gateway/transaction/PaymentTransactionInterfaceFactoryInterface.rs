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
// package org.allbinary.business.user.commerce.money.payment.gateway.transaction
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::user::commerce::inventory::order::OrderHistory::OrderHistory;
use crate::org::allbinary::business::user::commerce::money::payment::types::TenderType::TenderType;
use crate::java::lang::Exception::*;
use super::PaymentTransactionInterface::PaymentTransactionInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait PaymentTransactionInterfaceFactoryInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    // throws Exception
    fn getInstance(&mut self, orderHistory: Option<Rc<RefCell<OrderHistory>>>) -> Option<Rc<RefCell<dyn PaymentTransactionInterface>>>;
    

    // throws Exception
    fn getSaleTransaction(&mut self, tenderType: Option<Rc<RefCell<TenderType>>>) -> Option<Rc<RefCell<dyn PaymentTransactionInterface>>>;
    

    // throws Exception
    fn getCreditTransaction(&mut self, tenderType: Option<Rc<RefCell<TenderType>>>) -> Option<Rc<RefCell<dyn PaymentTransactionInterface>>>;
    

    // throws Exception
    fn getAuthorizationTransaction(&mut self, tenderType: Option<Rc<RefCell<TenderType>>>) -> Option<Rc<RefCell<dyn PaymentTransactionInterface>>>;
    

    // throws Exception
    fn getCaptureDelayedTransaction(&mut self, tenderType: Option<Rc<RefCell<TenderType>>>) -> Option<Rc<RefCell<dyn PaymentTransactionInterface>>>;
    

    // throws Exception
    fn getVoidTransaction(&mut self, tenderType: Option<Rc<RefCell<TenderType>>>) -> Option<Rc<RefCell<dyn PaymentTransactionInterface>>>;
    

    // throws Exception
    fn getInquiryTransaction(&mut self, tenderType: Option<Rc<RefCell<TenderType>>>) -> Option<Rc<RefCell<dyn PaymentTransactionInterface>>>;
}


