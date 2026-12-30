// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use super::ViewPositionBase::ViewPositionBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ViewPosition {
    pub base: ViewPositionBase,
    pub allbinaryLayer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ViewPosition
impl crate::java::lang::JavaCycles::JavaTrace for ViewPosition {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allbinaryLayer, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allbinaryLayer);
    }
}


impl ViewPosition {
    

    pub fn getInstanceD() -> Option<Rc<RefCell<dyn ViewPositionDyn>>> {
        return ViewPosition::new(0, 0, 0).map(|reference| reference as Rc<RefCell<dyn ViewPositionDyn>>);
    }
    

    pub fn new_struct(mut x: i32, mut y: i32, mut z: i32) -> Self {
        let mut this = Self {
            base: ViewPositionBase::new_struct(x.clone(), y.clone(), z.clone()),
            allbinaryLayer: None,
        };
        this.allbinaryLayer = crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer_NULL_ALLBINARY_LAYER.with(Clone::clone).clone();
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut x: i32, mut y: i32, mut z: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(x, y, z)))))
    }
    

    pub fn getX(&mut self) -> i32 {
        return crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paint_coordinate(&self.allbinaryLayer, 0).unwrap_or_else(|| jcall!(self.allbinaryLayer).getXP());
    }
    

    pub fn getY(&mut self) -> i32 {
        return crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paint_coordinate(&self.allbinaryLayer, 1).unwrap_or_else(|| jcall!(self.allbinaryLayer).getYP());
    }
    

    pub fn getZ(&mut self) -> i32 {
        return crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paint_coordinate(&self.allbinaryLayer, 2).unwrap_or_else(|| jcall!(self.allbinaryLayer).getZP());
    }
    

    pub fn getX2(&mut self) -> i32 {
        return ({ let java_value = { let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::view::ViewPosition::ViewPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) + ({ let java_value = crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paint_coordinate(&self.allbinaryLayer, 3).unwrap_or_else(|| jcall!(self.allbinaryLayer).getWidth()); java_value });
    }
    

    pub fn getY2(&mut self) -> i32 {
        return ({ let java_value = { let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getY(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::view::ViewPosition::ViewPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) + ({ let java_value = crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paint_coordinate(&self.allbinaryLayer, 4).unwrap_or_else(|| jcall!(self.allbinaryLayer).getHeight()); java_value });
    }
    

    pub fn getZ2(&mut self) -> i32 {
        return (((({ let java_value = (({ let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getZ(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::view::ViewPosition::ViewPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }) as i64); java_value }) + ({ let java_value = jcall!(self.allbinaryLayer).getDepth(); java_value }))) as i32);
    }
    

    pub fn setAllbinaryLayer(&mut self, mut allbinaryLayer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        self.allbinaryLayer = { let erased = (allbinaryLayer).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>) }) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ViewPosition ViewPositionBase GPoint ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::view::ViewPosition::ViewPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::view::ViewPosition::ViewPositionDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ViewPosition ViewPositionBase GPoint ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ViewPosition ViewPositionBase GPoint ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ViewPositionBase::default_struct(),
            allbinaryLayer: None,
        }
    }
}
impl std::ops::Deref for ViewPosition {
    type Target = ViewPositionBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ViewPosition {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait ViewPositionDyn: crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn {
    fn as_ViewPosition(&self) -> &ViewPosition;
    fn as_ViewPosition_mut(&mut self) -> &mut ViewPosition;
}
impl ViewPositionDyn for ViewPosition {
    fn as_ViewPosition(&self) -> &ViewPosition { self }
    fn as_ViewPosition_mut(&mut self) -> &mut ViewPosition { self }
}

impl crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn for ViewPosition {
    fn as_ViewPositionBase(&self) -> &crate::org::allbinary::view::ViewPositionBase::ViewPositionBase { &self.base }
    fn as_ViewPositionBase_mut(&mut self) -> &mut crate::org::allbinary::view::ViewPositionBase::ViewPositionBase { &mut self.base }
    fn getX2(&mut self) -> i32 { Self::getX2(self) }
    fn getY2(&mut self) -> i32 { Self::getY2(self) }
    fn getZ2(&mut self) -> i32 { Self::getZ2(self) }
    fn setAllbinaryLayer(&mut self, mut allbinaryLayer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) { Self::setAllbinaryLayer(self, allbinaryLayer) }
}
impl crate::org::allbinary::graphics::GPoint::GPointDyn for ViewPosition {
    fn as_GPoint(&self) -> &crate::org::allbinary::graphics::GPoint::GPoint { &self.base.base }
    fn as_GPoint_mut(&mut self) -> &mut crate::org::allbinary::graphics::GPoint::GPoint { &mut self.base.base }
    fn getX(&mut self) -> i32 { Self::getX(self) }
    fn getY(&mut self) -> i32 { Self::getY(self) }
    fn getZ(&mut self) -> i32 { Self::getZ(self) }
}


