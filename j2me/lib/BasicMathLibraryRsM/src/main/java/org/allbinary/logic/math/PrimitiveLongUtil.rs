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
// package org.allbinary.logic.math
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::PrimitiveLongSingleton::PrimitiveLongSingleton;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PrimitiveLongUtil {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub powerOfTen: i32,
    pub maxValue: i32,
    pub maxDigits: i32,
    pub charArray: Vec<char>,
    pub currentTotalDigits: i32,
    pub primitiveLongSingleton: Option<Rc<RefCell<PrimitiveLongSingleton>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PrimitiveLongUtil
impl crate::java::lang::JavaCycles::JavaTrace for PrimitiveLongUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.primitiveLongSingleton, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.primitiveLongSingleton);
    }
}


impl PrimitiveLongUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn createPowerOfTen(mut powerOfTen: i32) -> Option<Rc<RefCell<PrimitiveLongUtil>>> {
        let mut primitiveLongUtil: Option<Rc<RefCell<PrimitiveLongUtil>>> = PrimitiveLongUtil::new(powerOfTen.clone(), crate::java_into_object(({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone()));
        if powerOfTen % 10 != 0 {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(primitiveLongUtil.clone()), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(format!("{}: {:?}", "Exception", (String::from("Max must be power of 10")))));
        }
        return primitiveLongUtil.clone();
    }
    

    pub fn new_struct(mut powerOfTen: i32, mut unused: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Self {
        let mut this = Self {
            logUtil: None,
            powerOfTen: 0,
            maxValue: 0,
            maxDigits: 0,
            charArray: Vec::new(),
            currentTotalDigits: 0,
            primitiveLongSingleton: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.primitiveLongSingleton = PrimitiveLongSingleton::getInstance();
        this.maxDigits = { let java_value = (jcall!(MathUtil::MathUtil::getInstance()).getTotalDigits(powerOfTen.clone())).clone(); java_value };
        this.powerOfTen = powerOfTen.clone();
        this.maxValue = (powerOfTen * 10) - 1;
        this.charArray = vec!['\0'; (this.maxDigits) as usize];
        this
    }

    pub fn new(mut powerOfTen: i32, mut unused: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(powerOfTen, unused))))
    }
    

    pub fn getCharArray(&mut self, mut value: i32) -> Vec<char> {
        if value < 10 {
            self.setCurrentTotalDigits(1);
            return jcall!(self.primitiveLongSingleton).NUMBER_CHAR_ARRAYS[(value) as usize].clone();
        }
        if value > self.maxValue {
            self.setCurrentTotalDigits(3);
            return ({ let java_field = jcall!(self.primitiveLongSingleton).UNK.clone(); java_field }).clone();
        }
        let mut index: i32 = 0;
        let mut div: i32 = self.powerOfTen.clone();
        let mut lastValue: i32 = 0;
        while div >= 1 {
            let mut digit: i32 = (value - lastValue) / div;
            if digit >= 0 && digit < 10 {
                if digit == 0 && index == 0 {
                } else {
                    { let java_index = ({ let value = index; index += 1; value }) as usize; self.charArray[java_index] = { let java_value = (jcall!(self.primitiveLongSingleton).NUMBER_CHAR_ARRAY[(digit) as usize]).clone(); java_value }.clone(); };
                }
                lastValue += digit * div;
            }
            div = div / 10;
        }
        self.setCurrentTotalDigits(index.clone());
        return self.charArray.clone();
    }
    

    pub fn setCurrentTotalDigits(&mut self, mut currentTotalDigits: i32) {
        self.currentTotalDigits = currentTotalDigits.clone();
    }
    

    pub fn getCurrentTotalDigits(&mut self) -> i32 {
        return self.currentTotalDigits.clone();
    }
    

    pub fn getMaxDigits(&mut self) -> i32 {
        return self.maxDigits.clone();
    }
}

