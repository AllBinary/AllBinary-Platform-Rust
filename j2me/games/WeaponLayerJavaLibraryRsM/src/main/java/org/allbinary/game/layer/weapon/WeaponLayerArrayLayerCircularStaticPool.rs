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
// package org.allbinary.game.layer.weapon
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::WeaponLayer::WeaponLayer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct WeaponLayerArrayLayerCircularStaticPool {
    pub MAX: i32,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub WEAPONLAYER_ARRAY: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayerDyn>>>>>,
    pub TWO_WEAPONLAYER_ARRAY: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayerDyn>>>>>,
    pub THREE_WEAPONLAYER_ARRAY: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayerDyn>>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of WeaponLayerArrayLayerCircularStaticPool
impl crate::java::lang::JavaCycles::JavaTrace for WeaponLayerArrayLayerCircularStaticPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.WEAPONLAYER_ARRAY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TWO_WEAPONLAYER_ARRAY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.THREE_WEAPONLAYER_ARRAY, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.WEAPONLAYER_ARRAY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TWO_WEAPONLAYER_ARRAY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.THREE_WEAPONLAYER_ARRAY);
    }
}

pub static WeaponLayerArrayLayerCircularStaticPool_instance: crate::JavaStatic<Option<Rc<RefCell<WeaponLayerArrayLayerCircularStaticPool>>>> = crate::JavaStatic::new(|| WeaponLayerArrayLayerCircularStaticPool::new());

impl WeaponLayerArrayLayerCircularStaticPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            MAX: 0,
            circularIndexUtil: None,
            WEAPONLAYER_ARRAY: Vec::new(),
            TWO_WEAPONLAYER_ARRAY: Vec::new(),
            THREE_WEAPONLAYER_ARRAY: Vec::new(),
        };
        this.MAX = 5;
        this.circularIndexUtil = CircularIndexUtil::createInstance(this.MAX.clone());
        this.WEAPONLAYER_ARRAY = vec![Vec::new(); (this.MAX * 2) as usize];
        this.TWO_WEAPONLAYER_ARRAY = vec![Vec::new(); (this.MAX) as usize];
        this.THREE_WEAPONLAYER_ARRAY = vec![Vec::new(); (this.MAX) as usize];
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<WeaponLayerArrayLayerCircularStaticPool>>> {
        return WeaponLayerArrayLayerCircularStaticPool_instance.with(Clone::clone).clone();
    }
    

    pub fn init(&mut self) {
        for index in (0..self.MAX) {
            { let java_index = (index) as usize; self.WEAPONLAYER_ARRAY[java_index] = vec![None; (1) as usize]; };
            { let java_index = (index) as usize; self.TWO_WEAPONLAYER_ARRAY[java_index] = vec![None; (2) as usize]; };
            { let java_index = (index) as usize; self.THREE_WEAPONLAYER_ARRAY[java_index] = vec![None; (3) as usize]; };
        }
        self.WEAPONLAYER_ARRAY = self.WEAPONLAYER_ARRAY.clone();
        self.TWO_WEAPONLAYER_ARRAY = self.TWO_WEAPONLAYER_ARRAY.clone();
        self.THREE_WEAPONLAYER_ARRAY = self.THREE_WEAPONLAYER_ARRAY.clone();
    }
    

    pub fn getWeaponLayerArrays(&mut self, mut size: i32) -> Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayerDyn>>>>> {
        if size == 1 {
            return self.WEAPONLAYER_ARRAY.clone();
        } else if size == 2 {
            return self.TWO_WEAPONLAYER_ARRAY.clone();
        } else if size == 3 {
            return self.THREE_WEAPONLAYER_ARRAY.clone();
        }
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    // throws Exception
    pub fn getInstanceArray(&mut self, mut size: i32) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayerDyn>>>> {
        let mut weaponLayerArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayerDyn>>>> = self.getWeaponLayerArrays(size.clone())[(jcall!(self.circularIndexUtil).getIndex()) as usize].clone();
        jcall!(self.circularIndexUtil).next();
        return weaponLayerArray.clone();
    }
}

