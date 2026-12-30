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
// package org.allbinary.game.ag.layer.hud.basic.time
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::math::PrimitiveLongSingleton::PrimitiveLongSingleton;
use crate::org::allbinary::logic::math::PrimitiveLongUtil::PrimitiveLongUtil;
use crate::org::allbinary::time::GameTickTimeDelayHelper::GameTickTimeDelayHelper;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HudTimer {
    pub startTime: i64,
    pub hundredthTime: i64,
    pub maxTime: i64,
    pub modifier: i64,
    pub hundrethsString: Vec<char>,
    pub totalDigits: i32,
    pub primitiveLongUtil: Option<Rc<RefCell<PrimitiveLongUtil>>>,
    pub MAX: Vec<char>,
    pub gameTickTimeDelayHelper: Option<Rc<RefCell<GameTickTimeDelayHelper>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HudTimer
impl crate::java::lang::JavaCycles::JavaTrace for HudTimer {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.primitiveLongUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickTimeDelayHelper, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.primitiveLongUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickTimeDelayHelper);
    }
}


impl HudTimer {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut maxTime: i32) -> Self {
        let mut this = Self {
            startTime: 0_i64,
            hundredthTime: 0_i64,
            maxTime: 0_i64,
            modifier: 0_i64,
            hundrethsString: Vec::new(),
            totalDigits: 0,
            primitiveLongUtil: None,
            MAX: Vec::new(),
            gameTickTimeDelayHelper: None,
        };
        this.startTime = ((-1) as i64);
        this.hundrethsString = ({ let java_field = jcall!(PrimitiveLongSingleton::getInstance()).ZERO.clone(); java_field }).clone();
        this.totalDigits = 1;
        this.MAX = vec!['L', 'O', 'L'];
        this.gameTickTimeDelayHelper = GameTickTimeDelayHelperFactory::getInstance();
        this.primitiveLongUtil = { let java_value = (PrimitiveLongUtil::createPowerOfTen(maxTime.clone())).clone(); java_value };
        this.maxTime = ((maxTime) as i64);
        this
    }

    pub fn new(mut maxTime: i32) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(maxTime))))
    }
    

    pub fn start(&mut self) {
        self.hundredthTime = 0_i64;
        self.startTime = { let java_value = (({ let java_field = jcall!(self.gameTickTimeDelayHelper).startTime.clone(); java_field })).clone(); java_value }.clone();
    }
    

    pub fn get(&mut self) -> i64 {
        return self.hundredthTime.clone();
    }
    

    pub fn update(&mut self) {
        let mut lastLowerTime: i64 = self.hundredthTime.clone();
        let mut currentTime: i64 = ((self.modifier + ({ let java_field = jcall!(self.gameTickTimeDelayHelper).startTime.clone(); java_field })) - self.startTime);
        if currentTime < 0_i64 {
            currentTime = 0_i64;
        }
        self.hundredthTime = currentTime / 100_i64;
        if self.hundredthTime >= self.maxTime {
            if self.startTime > 0_i64 {
                self.hundrethsString = self.MAX.clone();
            }
        } else if lastLowerTime != self.hundredthTime {
            self.hundrethsString = { let java_value = (jcall!(self.primitiveLongUtil).getCharArray(((self.hundredthTime) as i32))).clone(); java_value };
            self.totalDigits = { let java_value = (jcall!(self.primitiveLongUtil).getCurrentTotalDigits()).clone(); java_value };
        }
    }
    

    pub fn reduce(&mut self, mut value: i32) {
        self.modifier -= ((value) as i64).clone();
    }
    

    pub fn add(&mut self, mut value: i32) {
        self.modifier += ((value) as i64).clone();
    }
    

    pub fn getTimeChars(&mut self) -> Vec<char> {
        return self.hundrethsString.clone();
    }
    

    pub fn getCurrentTotalDigits(&mut self) -> i32 {
        return self.totalDigits.clone();
    }
}

