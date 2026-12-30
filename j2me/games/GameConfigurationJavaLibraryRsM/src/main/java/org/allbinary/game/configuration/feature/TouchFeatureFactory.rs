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
// package org.allbinary.game.configuration.feature
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::TouchFeature::TouchFeature;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchFeatureFactory {
    pub TOUCH_ENABLED: Option<Rc<RefCell<TouchFeature>>>,
    pub SHOW_SCREEN_BUTTONS: Option<Rc<RefCell<TouchFeature>>>,
    pub AUTO_HIDE_SHOW_SCREEN_BUTTONS: Option<Rc<RefCell<TouchFeature>>>,
    pub HIDE_SCREEN_BUTTONS: Option<Rc<RefCell<TouchFeature>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchFeatureFactory
impl crate::java::lang::JavaCycles::JavaTrace for TouchFeatureFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TOUCH_ENABLED, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SHOW_SCREEN_BUTTONS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.AUTO_HIDE_SHOW_SCREEN_BUTTONS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.HIDE_SCREEN_BUTTONS, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TOUCH_ENABLED);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SHOW_SCREEN_BUTTONS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.AUTO_HIDE_SHOW_SCREEN_BUTTONS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.HIDE_SCREEN_BUTTONS);
    }
}

pub static TouchFeatureFactory_instance: crate::JavaStatic<Option<Rc<RefCell<TouchFeatureFactory>>>> = crate::JavaStatic::new(|| TouchFeatureFactory::new());

impl TouchFeatureFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TouchFeatureFactory>>> {
        return TouchFeatureFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            TOUCH_ENABLED: None,
            SHOW_SCREEN_BUTTONS: None,
            AUTO_HIDE_SHOW_SCREEN_BUTTONS: None,
            HIDE_SCREEN_BUTTONS: None,
        };
        this.TOUCH_ENABLED = TouchFeature::new(String::from("Touch Enabled"));
        this.SHOW_SCREEN_BUTTONS = TouchFeature::new(String::from("Show"));
        this.AUTO_HIDE_SHOW_SCREEN_BUTTONS = TouchFeature::new(String::from("Auto Hide (One Level)"));
        this.HIDE_SCREEN_BUTTONS = TouchFeature::new(String::from("Hide"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}

