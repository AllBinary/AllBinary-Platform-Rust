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

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicDecimal {
    pub units: i64,
    pub scaled: i32,
    pub factor: i32,
    pub factorValue: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicDecimal
impl crate::java::lang::JavaCycles::JavaTrace for BasicDecimal {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static BasicDecimal_ZERO_BIGDECIMAL: crate::JavaStatic<Option<Rc<RefCell<BasicDecimal>>>> = crate::JavaStatic::new(|| BasicDecimal::new(0_i64.clone()));

impl BasicDecimal {
    

    pub fn createBigDecimal(mut bigDecimal: Option<Rc<RefCell<BasicDecimal>>>) -> Option<Rc<RefCell<BasicDecimal>>> {
        return BasicDecimal::new(jcall!(bigDecimal).getUnscaled());
    }
    

    pub fn new_struct(mut units: i64) -> Self {
        let mut this = Self {
            units: 0_i64,
            scaled: 0,
            factor: 0,
            factorValue: 0,
        };
        this.factor = ({ let java_field = jcall!(ScaleFactorFactory::ScaleFactorFactory::getInstance()).DEFAULT_SCALE_FACTOR.clone(); java_field }).clone();
        this.factorValue = ({ let java_field = jcall!(ScaleFactorFactory::ScaleFactorFactory::getInstance()).DEFAULT_SCALE_VALUE.clone(); java_field }).clone();
        this.units = units.clone();
        this.updateScaled();
        this
    }

    pub fn new(mut units: i64) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(units))))
    }
    

    pub fn setint(&mut self, mut value: i32) {
        self.units = ((value) as i64);
        self.updateScaled();
    }
    

    pub fn setlong(&mut self, mut value: i64) {
        self.units = value.clone();
        self.updateScaled();
    }
    

    pub fn set(&mut self, mut bigDecimal: Option<Rc<RefCell<BasicDecimal>>>) {
        self.units = { let java_value = (jcall!(bigDecimal).getUnscaled()).clone(); java_value };
        self.updateScaled();
    }
    

    pub fn addint(&mut self, mut value: i32) {
        self.units = self.units + ((value) as i64);
        self.updateScaled();
    }
    

    pub fn addlong(&mut self, mut value: i64) {
        self.units = self.units + value;
        self.updateScaled();
    }
    

    pub fn add(&mut self, mut bigDecimal: Option<Rc<RefCell<BasicDecimal>>>) {
        self.units = { let java_value = (self.units + jcall!(bigDecimal).getUnscaled()).clone(); java_value };
        self.updateScaled();
    }
    

    pub fn subtractint(&mut self, mut value: i32) {
        self.units = self.units - ((value) as i64);
        self.updateScaled();
    }
    

    pub fn subtractlong(&mut self, mut value: i64) {
        self.units = self.units - value;
        self.updateScaled();
    }
    

    pub fn subtract(&mut self, mut bigDecimal: Option<Rc<RefCell<BasicDecimal>>>) {
        self.units = { let java_value = (self.units - jcall!(bigDecimal).getUnscaled()).clone(); java_value };
        self.updateScaled();
    }
    

    pub fn multiplyint(&mut self, mut value: i32) {
        self.units = self.units * ((value) as i64);
        self.updateScaled();
    }
    

    pub fn multiplylong(&mut self, mut value: i64) {
        self.units = self.units * value;
        self.updateScaled();
    }
    

    pub fn multiply(&mut self, mut bigDecimal: Option<Rc<RefCell<BasicDecimal>>>) {
        self.units = { let java_value = (self.units * jcall!(bigDecimal).getUnscaled()).clone(); java_value };
        self.updateScaled();
    }
    

    pub fn divideint(&mut self, mut value: i32) {
        self.units = self.units / ((value) as i64);
        self.updateScaled();
    }
    

    pub fn dividelong(&mut self, mut value: i64) {
        self.units = self.units / value;
        self.updateScaled();
    }
    

    pub fn divide(&mut self, mut bigDecimal: Option<Rc<RefCell<BasicDecimal>>>) {
        self.units = { let java_value = (self.units / jcall!(bigDecimal).getUnscaled()).clone(); java_value };
        self.updateScaled();
    }
    

    pub fn getUnscaled(&mut self) -> i64 {
        return self.units.clone();
    }
    

    pub fn updateScaled(&mut self) {
        self.scaled = (((self.units / ((self.factorValue) as i64))) as i32);
    }
    

    pub fn getScaled(&mut self) -> i32 {
        return self.scaled.clone();
    }
    

    pub fn toString(&mut self) -> String {
        return (self.units.clone()).to_string();
    }
    

    pub fn getScaledFactor(&mut self) -> i32 {
        return self.factor.clone();
    }
    

    pub fn getScaledFactorValue(&mut self) -> i32 {
        return self.factorValue.clone();
    }
}

