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
// package org.allbinary.game.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::LicenseLoadingType::LicenseLoadingType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LicenseLoadingTypeFactory {
    pub INITIAL_LOADING: Option<Rc<RefCell<LicenseLoadingType>>>,
    pub GAME_START: Option<Rc<RefCell<LicenseLoadingType>>>,
    pub LOGIN: Option<Rc<RefCell<LicenseLoadingType>>>,
    pub OTHER: Option<Rc<RefCell<LicenseLoadingType>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LicenseLoadingTypeFactory
impl crate::java::lang::JavaCycles::JavaTrace for LicenseLoadingTypeFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.INITIAL_LOADING, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.GAME_START, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LOGIN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.OTHER, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.INITIAL_LOADING);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.GAME_START);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LOGIN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.OTHER);
    }
}

pub static LicenseLoadingTypeFactory_instance: crate::JavaStatic<Option<Rc<RefCell<LicenseLoadingTypeFactory>>>> = crate::JavaStatic::new(|| LicenseLoadingTypeFactory::new());

impl LicenseLoadingTypeFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            INITIAL_LOADING: None,
            GAME_START: None,
            LOGIN: None,
            OTHER: None,
        };
        this.INITIAL_LOADING = LicenseLoadingType::new(String::from("Initial Loading"));
        this.GAME_START = LicenseLoadingType::new(String::from("Game Start"));
        this.LOGIN = LicenseLoadingType::new(String::from("Login"));
        this.OTHER = LicenseLoadingType::new(String::from("Other/Usually The First Non Demo Level"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getIntance() -> Option<Rc<RefCell<LicenseLoadingTypeFactory>>> {
        return LicenseLoadingTypeFactory_instance.with(Clone::clone).clone();
    }
}

