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
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct LicensingException {
    pub base: Exception,
}

pub static LicensingException_serialVersionUID: crate::JavaStatic<i64> = crate::JavaStatic::new(|| 1_i64);

impl LicensingException {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: Exception::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn new_struct1(mut msg: String) -> Self {
        let mut this = Self {
            base: Exception::new_struct1(msg.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new1(mut msg: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct1(msg))))
    }
}
impl std::ops::Deref for LicensingException {
    type Target = Exception;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for LicensingException {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



