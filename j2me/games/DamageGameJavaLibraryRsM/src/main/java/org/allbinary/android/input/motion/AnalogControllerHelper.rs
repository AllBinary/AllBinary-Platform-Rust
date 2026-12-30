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
// package org.allbinary.android.input.motion
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AnalogControllerHelper {
    pub reduceTimeFactor: i32,
    pub SCALE_VALUE: i32,
    pub rightTimeElapsedHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub leftTimeElapsedHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub downTimeElapsedHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub upTimeElapsedHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AnalogControllerHelper
impl crate::java::lang::JavaCycles::JavaTrace for AnalogControllerHelper {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rightTimeElapsedHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.leftTimeElapsedHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.downTimeElapsedHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.upTimeElapsedHelper, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rightTimeElapsedHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.leftTimeElapsedHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.downTimeElapsedHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.upTimeElapsedHelper);
    }
}


impl AnalogControllerHelper {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut reduceTimeFactor: i32) -> Self {
        let mut this = Self {
            reduceTimeFactor: 0,
            SCALE_VALUE: 0,
            rightTimeElapsedHelper: None,
            leftTimeElapsedHelper: None,
            downTimeElapsedHelper: None,
            upTimeElapsedHelper: None,
        };
        this.SCALE_VALUE = ({ let java_field = jcall!(AnalogControllerConfigurationFactory::AnalogControllerConfigurationFactory::getInstance()).SCALE_VALUE.clone(); java_field }).clone();
        this.rightTimeElapsedHelper = TimeDelayHelper::new(0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.leftTimeElapsedHelper = TimeDelayHelper::new(0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.downTimeElapsedHelper = TimeDelayHelper::new(0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.upTimeElapsedHelper = TimeDelayHelper::new(0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.reduceTimeFactor = reduceTimeFactor.clone();
        this
    }

    pub fn new(mut reduceTimeFactor: i32) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(reduceTimeFactor))))
    }
    

    // throws Exception
    pub fn right(&mut self, mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut xAnalogValue: i32) {
        jcall!(self.rightTimeElapsedHelper).as_TimeDelayHelper_mut().delay = ((self.SCALE_VALUE - xAnalogValue) >> self.reduceTimeFactor);
        if jcall!(self.rightTimeElapsedHelper).isTimeTNT() {
            jcall!(collidableDestroyableDamageableLayer).right();
        }
    }
    

    // throws Exception
    pub fn left(&mut self, mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut xAnalogValue: i32) {
        jcall!(self.leftTimeElapsedHelper).as_TimeDelayHelper_mut().delay = ((self.SCALE_VALUE + xAnalogValue) >> self.reduceTimeFactor);
        if jcall!(self.leftTimeElapsedHelper).isTimeTNT() {
            jcall!(collidableDestroyableDamageableLayer).left();
        }
    }
    

    // throws Exception
    pub fn up(&mut self, mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut xAnalogValue: i32) {
        jcall!(self.upTimeElapsedHelper).as_TimeDelayHelper_mut().delay = ((self.SCALE_VALUE - xAnalogValue) >> self.reduceTimeFactor);
        if jcall!(self.upTimeElapsedHelper).isTimeTNT() {
            jcall!(collidableDestroyableDamageableLayer).up();
        }
    }
    

    // throws Exception
    pub fn down(&mut self, mut collidableDestroyableDamageableLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut xAnalogValue: i32) {
        jcall!(self.downTimeElapsedHelper).as_TimeDelayHelper_mut().delay = ((self.SCALE_VALUE + xAnalogValue) >> self.reduceTimeFactor);
        if jcall!(self.downTimeElapsedHelper).isTimeTNT() {
            jcall!(collidableDestroyableDamageableLayer).down();
        }
    }
}

