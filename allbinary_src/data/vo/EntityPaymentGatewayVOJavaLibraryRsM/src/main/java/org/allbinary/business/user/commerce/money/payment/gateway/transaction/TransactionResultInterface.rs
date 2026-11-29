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
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait TransactionResultInterface: std::any::Any {
    

    fn toString(&mut self) -> String;
    

    fn getValues(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>;
    

    fn getResult(&mut self) -> String;
    

    fn getPnRef(&mut self) -> String;
    

    fn getRespMsg(&mut self) -> String;
    

    fn getAvsAddr(&mut self) -> String;
    

    fn getAvsZip(&mut self) -> String;
    

    fn getOrigResult(&mut self) -> String;
    

    fn getStatus(&mut self) -> String;
    

    fn getFraudCode(&mut self) -> String;
    

    fn getFraudMsg(&mut self) -> String;
    

    fn getErrCode(&mut self) -> String;
    

    fn getScore(&mut self) -> String;
    

    fn getReason1(&mut self) -> String;
    

    fn getReason2(&mut self) -> String;
    

    fn getReason3(&mut self) -> String;
    

    fn getException1(&mut self) -> String;
    

    fn getException2(&mut self) -> String;
    

    fn getException3(&mut self) -> String;
    

    fn getException4(&mut self) -> String;
    

    fn getException5(&mut self) -> String;
    

    fn getException6(&mut self) -> String;
    

    fn getException7(&mut self) -> String;
}


