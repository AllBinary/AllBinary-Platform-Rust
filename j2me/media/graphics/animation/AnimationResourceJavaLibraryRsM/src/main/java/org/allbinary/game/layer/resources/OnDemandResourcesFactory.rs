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
// package org.allbinary.game.layer.resources
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::OnDemandResources::OnDemandResources;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OnDemandResourcesFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OnDemandResourcesFactory
impl crate::java::lang::JavaCycles::JavaTrace for OnDemandResourcesFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl OnDemandResourcesFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn size(&mut self) -> i32 {
        return 0;
    }
    

    pub fn remove(&mut self, mut layerId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::OnDemandResources::OnDemandResourcesDyn>>> {
        return crate::org::allbinary::game::layer::resources::OnDemandResources::OnDemandResources_NULL_ON_DEMAND_RESOURCES.with(Clone::clone).clone();
    }
}
pub trait OnDemandResourcesFactoryDyn: std::any::Any {
    fn as_OnDemandResourcesFactory(&self) -> &OnDemandResourcesFactory;
    fn as_OnDemandResourcesFactory_mut(&mut self) -> &mut OnDemandResourcesFactory;
    fn size(&mut self) -> i32 { OnDemandResourcesFactory::size(self.as_OnDemandResourcesFactory_mut()) }
    fn remove(&mut self, mut layerId: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::OnDemandResources::OnDemandResourcesDyn>>> { OnDemandResourcesFactory::remove(self.as_OnDemandResourcesFactory_mut(), layerId) }
}
impl OnDemandResourcesFactoryDyn for OnDemandResourcesFactory {
    fn as_OnDemandResourcesFactory(&self) -> &OnDemandResourcesFactory { self }
    fn as_OnDemandResourcesFactory_mut(&mut self) -> &mut OnDemandResourcesFactory { self }
}


