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
// package org.allbinary.view
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::GPoint::GPoint;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ViewPositionBase {
    pub base: GPoint,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ViewPositionBase
impl crate::java::lang::JavaCycles::JavaTrace for ViewPositionBase {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static ViewPositionBase_NULL_VIEW_POSITION: crate::JavaStatic<Option<Rc<RefCell<dyn ViewPositionBaseDyn>>>> = crate::JavaStatic::new(|| ViewPositionBase::new(0, 0, 0).map(|reference| reference as Rc<RefCell<dyn ViewPositionBaseDyn>>));

impl ViewPositionBase {
    

    pub fn new_struct(mut x: i32, mut y: i32, mut z: i32) -> Self {
        let mut this = Self {
            base: GPoint::new_struct(x.clone(), y.clone(), z.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut x: i32, mut y: i32, mut z: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(x, y, z)))))
    }
    

    pub fn getX2(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getY2(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getZ2(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getZ(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn setAllbinaryLayer(&mut self, mut allbinaryLayer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ViewPositionBase GPoint ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ViewPositionBase GPoint ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: GPoint::default_struct(),
        }
    }
}
impl std::ops::Deref for ViewPositionBase {
    type Target = GPoint;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ViewPositionBase {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait ViewPositionBaseDyn: crate::org::allbinary::graphics::GPoint::GPointDyn {
    fn as_ViewPositionBase(&self) -> &ViewPositionBase;
    fn as_ViewPositionBase_mut(&mut self) -> &mut ViewPositionBase;
    fn getX2(&mut self) -> i32 { ViewPositionBase::getX2(self.as_ViewPositionBase_mut()) }
    fn getY2(&mut self) -> i32 { ViewPositionBase::getY2(self.as_ViewPositionBase_mut()) }
    fn getZ2(&mut self) -> i32 { ViewPositionBase::getZ2(self.as_ViewPositionBase_mut()) }
    fn setAllbinaryLayer(&mut self, mut allbinaryLayer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) { ViewPositionBase::setAllbinaryLayer(self.as_ViewPositionBase_mut(), allbinaryLayer) }
}
impl ViewPositionBaseDyn for ViewPositionBase {
    fn as_ViewPositionBase(&self) -> &ViewPositionBase { self }
    fn as_ViewPositionBase_mut(&mut self) -> &mut ViewPositionBase { self }
}

impl crate::org::allbinary::graphics::GPoint::GPointDyn for ViewPositionBase {
    fn as_GPoint(&self) -> &crate::org::allbinary::graphics::GPoint::GPoint { &self.base }
    fn as_GPoint_mut(&mut self) -> &mut crate::org::allbinary::graphics::GPoint::GPoint { &mut self.base }
}


