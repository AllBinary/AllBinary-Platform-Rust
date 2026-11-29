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
// package org.allbinary.business.init.db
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

pub trait DatabaseConnectionInfoInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    fn getUrl(&mut self) -> String;
    

    fn getJdbcDriver(&mut self) -> String;
    

    fn getName(&mut self) -> String;
    

    fn getUserName(&mut self) -> String;
    

    fn getPassword(&mut self) -> String;
    

    fn getHost(&mut self) -> String;
    

    fn getSchema(&mut self) -> String;
    

    fn getServer(&mut self) -> String;
    

    fn getPort(&mut self) -> String;
    

    fn setJdbcDriver(&mut self, value: String);
    

    fn setName(&mut self, value: String);
    

    fn setUserName(&mut self, value: String);
    

    fn setPassword(&mut self, value: String);
    

    fn setSchema(&mut self, value: String);
    

    fn setServer(&mut self, value: String);
    

    fn setPort(&mut self, value: String);
    

    fn getUserNameKey(&mut self) -> String;
    

    fn getPasswordKey(&mut self) -> String;
}


