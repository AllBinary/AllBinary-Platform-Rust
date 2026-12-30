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
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ThirdPartyStore {
    pub authorized: bool,
    pub name: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ThirdPartyStore
impl crate::java::lang::JavaCycles::JavaTrace for ThirdPartyStore {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl ThirdPartyStore {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut name: String) -> Self {
        let mut this = Self {
            authorized: false,
            name: String::new(),
        };
        this.name = name.clone();
        this
    }

    pub fn new(mut name: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(name))))
    }
    

    pub fn authorize(&mut self, mut clientInformationInterface: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
    }
    

    pub fn isAuthorized(&mut self) -> bool {
        return self.authorized.clone();
    }
    

    pub fn setAuthorized(&mut self, mut authorized: bool) {
        self.authorized = authorized.clone();
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
}
pub trait ThirdPartyStoreDyn: std::any::Any {
    fn as_ThirdPartyStore(&self) -> &ThirdPartyStore;
    fn as_ThirdPartyStore_mut(&mut self) -> &mut ThirdPartyStore;
    fn authorize(&mut self, mut clientInformationInterface: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { ThirdPartyStore::authorize(self.as_ThirdPartyStore_mut(), clientInformationInterface) }
    fn isAuthorized(&mut self) -> bool { ThirdPartyStore::isAuthorized(self.as_ThirdPartyStore_mut()) }
    fn setAuthorized(&mut self, mut authorized: bool) { ThirdPartyStore::setAuthorized(self.as_ThirdPartyStore_mut(), authorized) }
    fn getName(&mut self) -> String { ThirdPartyStore::getName(self.as_ThirdPartyStore_mut()) }
}
impl ThirdPartyStoreDyn for ThirdPartyStore {
    fn as_ThirdPartyStore(&self) -> &ThirdPartyStore { self }
    fn as_ThirdPartyStore_mut(&mut self) -> &mut ThirdPartyStore { self }
}


