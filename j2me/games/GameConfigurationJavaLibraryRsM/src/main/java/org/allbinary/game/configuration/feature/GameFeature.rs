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
use super::Feature::Feature;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameFeature {
    pub base: Feature,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameFeature
impl crate::java::lang::JavaCycles::JavaTrace for GameFeature {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl GameFeature {
    

    pub fn new_struct(mut name: String) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String) {
        let this: &mut Self = self;
    this.base.init_struct(name.clone());
        // super(...) is in the struct literal above
    }

    pub fn new(mut name: String) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name);
        this
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameFeature Feature ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::feature::GameFeature::GameFeatureDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::GameFeature::GameFeatureDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GameFeature Feature ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Feature::default_struct(),
        }
    }
}
impl std::ops::Deref for GameFeature {
    type Target = Feature;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameFeature {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait GameFeatureDyn: crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn {
    fn as_GameFeature(&self) -> &GameFeature;
    fn as_GameFeature_mut(&mut self) -> &mut GameFeature;
}
impl GameFeatureDyn for GameFeature {
    fn as_GameFeature(&self) -> &GameFeature { self }
    fn as_GameFeature_mut(&mut self) -> &mut GameFeature { self }
}

impl crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn for GameFeature {
    fn as_Feature(&self) -> &crate::org::allbinary::game::configuration::feature::Feature::Feature { &self.base }
    fn as_Feature_mut(&mut self) -> &mut crate::org::allbinary::game::configuration::feature::Feature::Feature { &mut self.base }
}


