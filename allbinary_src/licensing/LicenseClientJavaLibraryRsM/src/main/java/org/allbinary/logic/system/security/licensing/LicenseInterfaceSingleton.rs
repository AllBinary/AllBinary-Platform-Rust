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
use super::AbeLicenseInterface::AbeLicenseInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct LicenseInterfaceSingleton {
}

pub static mut LicenseInterfaceSingleton_licenseInterface: std::cell::LazyCell<Option<Rc<RefCell<dyn AbeLicenseInterface>>>> = std::cell::LazyCell::new(|| AbeNoLicense::AbeNoLicense::getInstance().map(|reference| reference as Rc<RefCell<dyn AbeLicenseInterface>>));

impl LicenseInterfaceSingleton {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn AbeLicenseInterface>>> {
        return unsafe { LicenseInterfaceSingleton_licenseInterface.clone() }.clone();
    }
    

    pub fn init(mut licenseInterface: Option<Rc<RefCell<dyn AbeLicenseInterface>>>) {
        if licenseInterface.is_some() {
            unsafe { *LicenseInterfaceSingleton_licenseInterface = licenseInterface.clone() };
        }
    }
}

