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
// package org.allbinary.logic.system.security.licensing
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use super::LicenseType::LicenseType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait AbeLicenseInterface: std::any::Any {
    

    fn hasKey(&mut self) -> bool;
    

    fn getKey(&mut self, keyName: String) -> String;
    

    fn getLicenseId(&mut self) -> String;
    

    fn getServers(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>;
    

    fn getSpecial(&mut self) -> String;
    

    fn getLicenseType(&mut self) -> Option<Rc<RefCell<LicenseType>>>;
    

    fn isValid(&mut self) -> bool;
    

    fn toString(&mut self) -> String;
}


