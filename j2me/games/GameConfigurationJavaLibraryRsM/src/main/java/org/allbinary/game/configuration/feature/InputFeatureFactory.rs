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
use super::InputFeature::InputFeature;
use super::Features::Features;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InputFeatureFactory {
    pub REMOVE_DUPLICATE_KEY_PRESSES: Option<Rc<RefCell<InputFeature>>>,
    pub INPUT_MAPPING: Option<Rc<RefCell<InputFeature>>>,
    pub MULTI_KEY_PRESS: Option<Rc<RefCell<InputFeature>>>,
    pub SINGLE_KEY_REPEAT_PRESS: Option<Rc<RefCell<InputFeature>>>,
    pub SINGLE_KEY_PRESS: Option<Rc<RefCell<InputFeature>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InputFeatureFactory
impl crate::java::lang::JavaCycles::JavaTrace for InputFeatureFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.REMOVE_DUPLICATE_KEY_PRESSES, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.INPUT_MAPPING, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MULTI_KEY_PRESS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SINGLE_KEY_REPEAT_PRESS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SINGLE_KEY_PRESS, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.REMOVE_DUPLICATE_KEY_PRESSES);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.INPUT_MAPPING);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MULTI_KEY_PRESS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SINGLE_KEY_REPEAT_PRESS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SINGLE_KEY_PRESS);
    }
}

pub static InputFeatureFactory_instance: crate::JavaStatic<Option<Rc<RefCell<InputFeatureFactory>>>> = crate::JavaStatic::new(|| InputFeatureFactory::new());

impl InputFeatureFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<InputFeatureFactory>>> {
        return InputFeatureFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            REMOVE_DUPLICATE_KEY_PRESSES: None,
            INPUT_MAPPING: None,
            MULTI_KEY_PRESS: None,
            SINGLE_KEY_REPEAT_PRESS: None,
            SINGLE_KEY_PRESS: None,
        };
        this.REMOVE_DUPLICATE_KEY_PRESSES = InputFeature::new(String::from("Remove Duplicate Key Presses"));
        this.INPUT_MAPPING = InputFeature::new(String::from("Input Mapping"));
        this.MULTI_KEY_PRESS = InputFeature::new(String::from("Multi Key Press"));
        this.SINGLE_KEY_REPEAT_PRESS = InputFeature::new(String::from("Single Key Repeat Press"));
        this.SINGLE_KEY_PRESS = InputFeature::new(String::from("Single Key Press"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn isSingleKeyProcessing(&mut self) -> bool {
        let mut features: Option<Rc<RefCell<Features>>> = Features::getInstance();
        if jcall!(features).isFeature(self.SINGLE_KEY_REPEAT_PRESS.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) || jcall!(features).isFeature(self.SINGLE_KEY_PRESS.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)) {
            return true;
        } else {
            return false;
        }
    }
}

