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
// package org.allbinary.game.ag.layer.pickup.health
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::health::HealthInterface::HealthInterface;
use crate::org::allbinary::game::health::HealthInterfaceCompositeInterface::HealthInterfaceCompositeInterface;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPool;
use crate::org::allbinary::layer::AllBinaryLayerFactoryInterface::AllBinaryLayerFactoryInterface;
use crate::java::lang::Exception::*;
use super::HealLayer::HealLayer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HealLayerCircularStaticPool {
    pub base: AllBinaryLayerCircularPool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HealLayerCircularStaticPool
impl crate::java::lang::JavaCycles::JavaTrace for HealLayerCircularStaticPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl HealLayerCircularStaticPool {
    

    pub fn new_struct(mut allbinaryLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryLayerFactoryInterface>>>, mut total: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(allbinaryLayerFactoryInterface, total);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut allbinaryLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryLayerFactoryInterface>>>, mut total: i32) {
        let this: &mut Self = self;
    this.base = AllBinaryLayerCircularPool::new_struct();
        { let java_arguments = (allbinaryLayerFactoryInterface.clone(), total.clone(),); this.base.initAllBinaryLayerCircularPool(java_arguments.0, java_arguments.1) };
    }

    pub fn new(mut allbinaryLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryLayerFactoryInterface>>>, mut total: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(allbinaryLayerFactoryInterface, total);
        this
    }
    

    // throws Exception
    pub fn visit(&mut self, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        let mut healLayer: Option<Rc<RefCell<HealLayer>>> = { let java_object = (self.getNextInstance()).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<HealLayer, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<HealLayer>>>>().expect("ClassCastException").clone() }) };
        let mut healthInterfaceCompositeInterface: Option<Rc<RefCell<dyn HealthInterfaceCompositeInterface>>> = { let reference = (sourceLayerInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn HealthInterfaceCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut healthInterface: Option<Rc<RefCell<dyn HealthInterface>>> = jcall!(healthInterfaceCompositeInterface).getHealthInterface().map(|reference| reference as Rc<RefCell<dyn HealthInterface>>);
        jcall!(healLayer).visit(healthInterface.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HealLayerCircularStaticPool AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HealLayerCircularStaticPool AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " HealLayerCircularStaticPool AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: AllBinaryLayerCircularPool::new_struct(),
        }
    }
}
impl std::ops::Deref for HealLayerCircularStaticPool {
    type Target = AllBinaryLayerCircularPool;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HealLayerCircularStaticPool {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn for HealLayerCircularStaticPool {
    fn as_AllBinaryLayerCircularPool(&self) -> &crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPool { &self.base }
    fn as_AllBinaryLayerCircularPool_mut(&mut self) -> &mut crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPool { &mut self.base }
}
impl crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn for HealLayerCircularStaticPool {
    fn as_BaseCircularPool(&self) -> &crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &self.base.base }
    fn as_BaseCircularPool_mut(&mut self) -> &mut crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &mut self.base.base }
}


