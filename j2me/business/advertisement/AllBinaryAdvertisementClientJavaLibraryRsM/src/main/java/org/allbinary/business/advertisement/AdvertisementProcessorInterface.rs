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
// package org.allbinary.business.advertisement
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AdvertisementProcessorInterface {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AdvertisementProcessorInterface
impl crate::java::lang::JavaCycles::JavaTrace for AdvertisementProcessorInterface {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl AdvertisementProcessorInterface {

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
    

    pub fn process(&mut self) {
    }
    

    pub fn start(&mut self) {
    }
    

    pub fn stop(&mut self) {
    }
}
pub trait AdvertisementProcessorInterfaceDyn: std::any::Any {
    fn as_AdvertisementProcessorInterface(&self) -> &AdvertisementProcessorInterface;
    fn as_AdvertisementProcessorInterface_mut(&mut self) -> &mut AdvertisementProcessorInterface;
    fn process(&mut self) { AdvertisementProcessorInterface::process(self.as_AdvertisementProcessorInterface_mut()) }
    fn start(&mut self) { AdvertisementProcessorInterface::start(self.as_AdvertisementProcessorInterface_mut()) }
    fn stop(&mut self) { AdvertisementProcessorInterface::stop(self.as_AdvertisementProcessorInterface_mut()) }
}
impl AdvertisementProcessorInterfaceDyn for AdvertisementProcessorInterface {
    fn as_AdvertisementProcessorInterface(&self) -> &AdvertisementProcessorInterface { self }
    fn as_AdvertisementProcessorInterface_mut(&mut self) -> &mut AdvertisementProcessorInterface { self }
}


