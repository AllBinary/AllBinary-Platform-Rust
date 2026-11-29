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
// package org.allbinary.data.tables.user.commerce.money.payment.transaction
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::business::user::commerce::money::payment::gateway::transaction::TransactionResultInterface::TransactionResultInterface;
use crate::org::allbinary::data::tables::BasicDataTableInterface::BasicDataTableInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait TransactionResultEntityInterface: BasicDataTableInterface {
    

    fn getTransactionResultInterface(&mut self, orderNumber: String) -> Option<Rc<RefCell<dyn TransactionResultInterface>>>;
    

    fn remove(&mut self, userName: String, orderNumber: String);
    

    fn add(&mut self, userName: String, orderNumber: String, resultInterface: Option<Rc<RefCell<dyn TransactionResultInterface>>>);
}


