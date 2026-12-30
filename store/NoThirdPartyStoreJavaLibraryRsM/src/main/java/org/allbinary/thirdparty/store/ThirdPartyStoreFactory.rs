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
// package org.allbinary.thirdparty.store
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::NoThirdPartyStore::NoThirdPartyStore;
use super::ThirdPartyStore::ThirdPartyStore;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ThirdPartyStoreFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ThirdPartyStoreFactory
impl crate::java::lang::JavaCycles::JavaTrace for ThirdPartyStoreFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ThirdPartyStoreFactory_instance: crate::JavaStatic<Option<Rc<RefCell<NoThirdPartyStore>>>> = crate::JavaStatic::new(|| NoThirdPartyStore::new());

impl ThirdPartyStoreFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn crate::org::allbinary::thirdparty::store::ThirdPartyStore::ThirdPartyStoreDyn>>> {
        return ThirdPartyStoreFactory_instance.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thirdparty::store::ThirdPartyStore::ThirdPartyStoreDyn>>);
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

