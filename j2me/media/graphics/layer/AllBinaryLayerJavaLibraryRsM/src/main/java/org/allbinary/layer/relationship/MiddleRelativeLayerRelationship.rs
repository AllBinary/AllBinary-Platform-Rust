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
// package org.allbinary.layer.relationship
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::java::lang::Exception::*;
use super::RelativeLayerRelationship::RelativeLayerRelationship;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MiddleRelativeLayerRelationship {
    pub base: RelativeLayerRelationship,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MiddleRelativeLayerRelationship
impl crate::java::lang::JavaCycles::JavaTrace for MiddleRelativeLayerRelationship {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl MiddleRelativeLayerRelationship {
    

    pub fn new_struct(mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Self {
        let mut this = Self {
            base: RelativeLayerRelationship::new_struct(layer.clone(), { let java_argument = jcall!(PointFactory::getInstance()).createXY({ let java_argument = jcall!(layer).getHalfWidth(); java_argument }, { let java_argument = jcall!(layer).getHalfHeight(); java_argument }); java_argument }, { let java_argument = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance(); java_argument }),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layer)))))
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " MiddleRelativeLayerRelationship RelativeLayerRelationship RelativeRelationship ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " MiddleRelativeLayerRelationship RelativeLayerRelationship RelativeRelationship ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " MiddleRelativeLayerRelationship RelativeLayerRelationship RelativeRelationship ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: RelativeLayerRelationship::default_struct(),
        }
    }
}
impl std::ops::Deref for MiddleRelativeLayerRelationship {
    type Target = RelativeLayerRelationship;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MiddleRelativeLayerRelationship {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn for MiddleRelativeLayerRelationship {
    fn as_RelativeLayerRelationship(&self) -> &crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationship { &self.base }
    fn as_RelativeLayerRelationship_mut(&mut self) -> &mut crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationship { &mut self.base }
}
impl crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn for MiddleRelativeLayerRelationship {
    fn as_RelativeRelationship(&self) -> &crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship { &self.base.base }
    fn as_RelativeRelationship_mut(&mut self) -> &mut crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship { &mut self.base.base }
    fn getX(&mut self) -> i32 { crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationship::getX(crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn::as_RelativeLayerRelationship_mut(self)) }
    fn getY(&mut self) -> i32 { crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationship::getY(crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn::as_RelativeLayerRelationship_mut(self)) }
    fn getZ(&mut self) -> i32 { crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationship::getZ(crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn::as_RelativeLayerRelationship_mut(self)) }
}


