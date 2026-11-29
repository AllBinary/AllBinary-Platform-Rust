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
// package org.allbinary.logic.communication.smtp.configuration.server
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

pub trait EmailServerConfigurationInterface: std::any::Any {
    

    fn setSmtpServer(&mut self, value: String);
    

    fn getSmtpServer(&mut self) -> String;
    

    fn getAccountName(&mut self) -> String;
    

    fn setAccountName(&mut self, accountName: String);
    

    fn getPassword(&mut self) -> String;
    

    fn setPassword(&mut self, password: String);
    

    fn log(&mut self);
    

    fn toString(&mut self) -> String;
}


