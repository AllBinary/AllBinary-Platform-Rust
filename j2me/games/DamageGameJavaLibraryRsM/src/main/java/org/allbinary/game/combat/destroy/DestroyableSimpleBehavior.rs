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
// package org.allbinary.game.combat.destroy
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer;
use super::DestroyableBaseBehavior::DestroyableBaseBehavior;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DestroyableSimpleBehavior {
    pub base: DestroyableBaseBehavior,
    pub ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>,
    pub destroyed: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DestroyableSimpleBehavior
impl crate::java::lang::JavaCycles::JavaTrace for DestroyableSimpleBehavior {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ownerLayer, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ownerLayer);
    }
}

impl crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface for DestroyableSimpleBehavior {
    fn isDestroyed(&mut self) -> bool { Self::isDestroyed(self) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for DestroyableSimpleBehavior {
    fn getName(&mut self) -> String { crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehavior::getName(crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn::as_DestroyableBaseBehavior_mut(self)) }
}

impl DestroyableSimpleBehavior {
    

    pub fn new_struct(mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) -> Self {
        let mut this = Self {
            base: DestroyableBaseBehavior::new_struct(),
            ownerLayer: None,
            destroyed: false,
        };
        this.destroyed = false;
        this.ownerLayer = ownerLayer.clone();
        this
    }

    pub fn new(mut ownerLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(ownerLayer)))))
    }
    

    pub fn isDestroyed(&mut self) -> bool {
        return self.destroyed.clone();
    }
    

    pub fn setDestroyed(&mut self, mut destroyed: bool) {
        self.destroyed = destroyed.clone();
        if { let java_arguments = (); crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn::isDestroyed(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::combat::destroy::DestroyableSimpleBehavior::DestroyableSimpleBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            { let java_arguments = (self.ownerLayer.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>),); crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn::add(jcall!(DestroyedLayerProcessor::DestroyedLayerProcessor::getInstance()), java_arguments.0) };
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " DestroyableSimpleBehavior DestroyableBaseBehavior ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::destroy::DestroyableSimpleBehavior::DestroyableSimpleBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::destroy::DestroyableSimpleBehavior::DestroyableSimpleBehaviorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " DestroyableSimpleBehavior DestroyableBaseBehavior ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: DestroyableBaseBehavior::default_struct(),
            ownerLayer: None,
            destroyed: false,
        }
    }
}
impl std::ops::Deref for DestroyableSimpleBehavior {
    type Target = DestroyableBaseBehavior;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DestroyableSimpleBehavior {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait DestroyableSimpleBehaviorDyn: crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn {
    fn as_DestroyableSimpleBehavior(&self) -> &DestroyableSimpleBehavior;
    fn as_DestroyableSimpleBehavior_mut(&mut self) -> &mut DestroyableSimpleBehavior;
}
impl DestroyableSimpleBehaviorDyn for DestroyableSimpleBehavior {
    fn as_DestroyableSimpleBehavior(&self) -> &DestroyableSimpleBehavior { self }
    fn as_DestroyableSimpleBehavior_mut(&mut self) -> &mut DestroyableSimpleBehavior { self }
}

impl crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehaviorDyn for DestroyableSimpleBehavior {
    fn as_DestroyableBaseBehavior(&self) -> &crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehavior { &self.base }
    fn as_DestroyableBaseBehavior_mut(&mut self) -> &mut crate::org::allbinary::game::combat::destroy::DestroyableBaseBehavior::DestroyableBaseBehavior { &mut self.base }
    fn isDestroyed(&mut self) -> bool { Self::isDestroyed(self) }
    fn setDestroyed(&mut self, mut destroyed: bool) { Self::setDestroyed(self, destroyed) }
}


