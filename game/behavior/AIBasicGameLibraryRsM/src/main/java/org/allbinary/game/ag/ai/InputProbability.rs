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
// package org.allbinary.game.ag.ai
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::ABHashtable::ABHashtable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InputProbability {
    pub likelyhoodIntegerArray: Vec<Vec<Option<i32>>>,
    pub repeatLikelyhoodIntegerArray: Vec<Option<i32>>,
    pub max: i32,
    pub timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InputProbability
impl crate::java::lang::JavaCycles::JavaTrace for InputProbability {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.timeDelayHelper, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.timeDelayHelper);
    }
}

pub static mut InputProbability_INPUT_PROBABILITY: std::cell::LazyCell<Option<i32>> = std::cell::LazyCell::new(|| jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0));

impl InputProbability {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut likelyhoodIntegerArray: Vec<Vec<Option<i32>>>, mut repeatLikelyhoodIntegerArray: Vec<Option<i32>>, mut max: i32, mut timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>) -> Self {
        let mut this = Self {
            likelyhoodIntegerArray: Vec::new(),
            repeatLikelyhoodIntegerArray: Vec::new(),
            max: 0,
            timeDelayHelper: None,
        };
        this.likelyhoodIntegerArray = likelyhoodIntegerArray.clone();
        this.repeatLikelyhoodIntegerArray = repeatLikelyhoodIntegerArray.clone();
        this.max = max.clone();
        this.timeDelayHelper = timeDelayHelper.clone();
        this
    }

    pub fn new(mut likelyhoodIntegerArray: Vec<Vec<Option<i32>>>, mut repeatLikelyhoodIntegerArray: Vec<Option<i32>>, mut max: i32, mut timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(likelyhoodIntegerArray, repeatLikelyhoodIntegerArray, max, timeDelayHelper)))))
    }
    

    pub fn getLikelyhoodIntegerArray(&mut self) -> Vec<Vec<Option<i32>>> {
        return self.likelyhoodIntegerArray.clone();
    }
    

    pub fn getRepeatLikelyhoodIntegerArray(&mut self) -> Vec<Option<i32>> {
        return self.repeatLikelyhoodIntegerArray.clone();
    }
    

    pub fn getMax(&mut self) -> i32 {
        return self.max.clone();
    }
    

    pub fn getTimeDelayHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>> {
        return self.timeDelayHelper.clone();
    }
    

    pub fn toHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        let mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashtable();
        jcall!(hashtable).put(crate::java_into_object(unsafe { InputProbability_INPUT_PROBABILITY.clone() }.clone()), crate::java_into_object(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::ag::ai::InputProbability::InputProbability>(crate::java::lang::JavaSelf::java_self_address(&*self))));
        return hashtable.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " InputProbability ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            likelyhoodIntegerArray: Vec::new(),
            repeatLikelyhoodIntegerArray: Vec::new(),
            max: 0,
            timeDelayHelper: None,
        }
    }
}

