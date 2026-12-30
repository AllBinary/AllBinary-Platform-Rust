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
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InGameFeatureChoiceGroups {
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InGameFeatureChoiceGroups
impl crate::java::lang::JavaCycles::JavaTrace for InGameFeatureChoiceGroups {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
    }
}

pub static mut InGameFeatureChoiceGroups_gameFeatureChoiceGroupsExclusive: std::cell::LazyCell<Option<Rc<RefCell<InGameFeatureChoiceGroups>>>> = std::cell::LazyCell::new(|| InGameFeatureChoiceGroups::new());
pub static mut InGameFeatureChoiceGroups_gameFeatureChoiceGroupsMultiple: std::cell::LazyCell<Option<Rc<RefCell<InGameFeatureChoiceGroups>>>> = std::cell::LazyCell::new(|| InGameFeatureChoiceGroups::new());

impl InGameFeatureChoiceGroups {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            hashtable: None,
        };
        this.hashtable = jcall!(StdUtil::getInstance()).createHashtable();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getExclusiveInstance() -> Option<Rc<RefCell<InGameFeatureChoiceGroups>>> {
        return unsafe { InGameFeatureChoiceGroups_gameFeatureChoiceGroupsExclusive.clone() }.clone();
    }
    

    pub fn getMultipleInstance() -> Option<Rc<RefCell<InGameFeatureChoiceGroups>>> {
        return unsafe { InGameFeatureChoiceGroups_gameFeatureChoiceGroupsMultiple.clone() }.clone();
    }
    

    pub fn get(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return self.hashtable.clone();
    }
    

    pub fn add(&mut self, mut name: String, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        jcall!(self.hashtable).put(crate::java_into_object(name.clone()), crate::java_into_object(list.clone()));
    }
}

