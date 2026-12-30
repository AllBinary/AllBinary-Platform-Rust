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
use crate::org::allbinary::game::configuration::event::ChangedGameFeatureListener::ChangedGameFeatureListener;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Feature {
    pub name: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Feature
impl crate::java::lang::JavaCycles::JavaTrace for Feature {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static mut Feature_hashtable: std::cell::LazyCell<Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>> = std::cell::LazyCell::new(|| jcall!(StdUtil::getInstance()).createHashtable());

impl Feature {
    

    pub fn new_struct(mut name: String) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String) {
        let this: &mut Self = self;
        this.name = name.clone();
        Feature::add(name.clone(), crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
        jcall!(ChangedGameFeatureListener::getInstance()).add(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)));
    }

    pub fn new(mut name: String) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name);
        this
    }
    

    pub fn getInstance(mut name: String) -> Option<Rc<RefCell<dyn FeatureDyn>>> {
        return { let erased = (jcall!(unsafe { Feature_hashtable.clone() }).get(crate::java_into_object(name.clone()))).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn FeatureDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::configuration::feature::Feature::Feature>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn FeatureDyn>>) }) };
    }
    

    pub fn add(mut name: String, mut gameFeature: Option<Rc<RefCell<dyn FeatureDyn>>>) {
        jcall!(unsafe { Feature_hashtable.clone() }).put(crate::java_into_object(name.clone()), crate::java::lang::JavaSelf::java_box_reference(gameFeature.clone()));
    }
    

    pub fn toString(&mut self) -> String {
        return { let java_arguments = (); crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn::getName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Feature ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            name: String::new(),
        }
    }
}
pub trait FeatureDyn: std::any::Any {
    fn as_Feature(&self) -> &Feature;
    fn as_Feature_mut(&mut self) -> &mut Feature;
    fn toString(&mut self) -> String { Feature::toString(self.as_Feature_mut()) }
    fn getName(&mut self) -> String { Feature::getName(self.as_Feature_mut()) }
}
impl FeatureDyn for Feature {
    fn as_Feature(&self) -> &Feature { self }
    fn as_Feature_mut(&mut self) -> &mut Feature { self }
}


