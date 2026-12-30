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
// package org.allbinary.game.layer.pickup
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPool;
use crate::java::lang::Exception::*;
use super::PickupLayer::PickupLayer;
use super::PickedUpLayerInterface::PickedUpLayerInterface;
use super::PickedUpLayerInterfaceFactoryInterface::PickedUpLayerInterfaceFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PickupLayerCircularStaticPool {
    pub base: AllBinaryLayerCircularPool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PickupLayerCircularStaticPool
impl crate::java::lang::JavaCycles::JavaTrace for PickupLayerCircularStaticPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static mut PickupLayerCircularStaticPool_SINGLETON: std::cell::LazyCell<Option<Rc<RefCell<PickupLayerCircularStaticPool>>>> = std::cell::LazyCell::new(|| PickupLayerCircularStaticPool::new());

impl PickupLayerCircularStaticPool {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: AllBinaryLayerCircularPool::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<PickupLayerCircularStaticPool>>> {
        return unsafe { PickupLayerCircularStaticPool_SINGLETON.clone() }.clone();
    }
    

    // throws Exception
    pub fn getInstanceXYZ(&mut self, mut pickedUpLayerInterfaceFactoryInterface: Option<Rc<RefCell<dyn PickedUpLayerInterfaceFactoryInterface>>>, mut x: i32, mut y: i32, mut z: i32) -> Option<Rc<RefCell<dyn PickedUpLayerInterface>>> {
        let mut pickupLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::pickup::PickupLayer::PickupLayerDyn>>> = { let erased = (self.getNextInstance()).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::pickup::PickupLayer::PickupLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::pickup::PickupLayer::PickupLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::pickup::PickupLayer::PickupLayerDyn>>) }) };
        jcall!(pickupLayer).initXYZ(x.clone(), y.clone(), z.clone());
        { let java_receiver = pickupLayer.clone(); let java_arguments = (pickedUpLayerInterfaceFactoryInterface.clone(), { let java_argument = jcall!(pickedUpLayerInterfaceFactoryInterface).getAnimationInterface(); java_argument },); jcall!(java_receiver).init(java_arguments.0, java_arguments.1); };
        return pickupLayer.clone().map(|_java_reference| -> Rc<RefCell<dyn PickedUpLayerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") });
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PickupLayerCircularStaticPool AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PickupLayerCircularStaticPool AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " PickupLayerCircularStaticPool AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
        }
        this
    }
}
impl std::ops::Deref for PickupLayerCircularStaticPool {
    type Target = AllBinaryLayerCircularPool;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PickupLayerCircularStaticPool {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn for PickupLayerCircularStaticPool {
    fn as_AllBinaryLayerCircularPool(&self) -> &crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPool { &self.base }
    fn as_AllBinaryLayerCircularPool_mut(&mut self) -> &mut crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPool { &mut self.base }
}
impl crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn for PickupLayerCircularStaticPool {
    fn as_BaseCircularPool(&self) -> &crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &self.base.base }
    fn as_BaseCircularPool_mut(&mut self) -> &mut crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &mut self.base.base }
}


