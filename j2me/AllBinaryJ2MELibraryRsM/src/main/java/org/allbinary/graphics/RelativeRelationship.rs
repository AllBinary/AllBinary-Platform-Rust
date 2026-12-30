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
// package org.allbinary.graphics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use super::GPoint::GPoint;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RelativeRelationship {
    pub typesAllowedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RelativeRelationship
impl crate::java::lang::JavaCycles::JavaTrace for RelativeRelationship {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.typesAllowedList, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.typesAllowedList);
    }
}

pub static RelativeRelationship_NULL_RELATIVE_RELATIONSHIP: crate::JavaStatic<Option<Rc<RefCell<dyn RelativeRelationshipDyn>>>> = crate::JavaStatic::new(|| RelativeRelationship::new({ let java_argument = ({ let java_field = jcall!(PointFactory::PointFactory::getInstance()).ZERO_ZERO.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn RelativeRelationshipDyn>>));

impl RelativeRelationship {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>, mut typesAllowedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Self {
        let mut this = Self {
            typesAllowedList: None,
            x: 0,
            y: 0,
            z: 0,
        };
        this.x = { let java_value = (jcall!(point).getX()).clone(); java_value };
        this.y = { let java_value = (jcall!(point).getY()).clone(); java_value };
        this.z = { let java_value = (jcall!(point).getZ()).clone(); java_value };
        this.typesAllowedList = typesAllowedList.clone();
        this
    }

    pub fn new(mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>, mut typesAllowedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(point, typesAllowedList))))
    }
    

    pub fn getX(&mut self) -> i32 {
        return self.x.clone();
    }
    

    pub fn getY(&mut self) -> i32 {
        return self.y.clone();
    }
    

    pub fn getZ(&mut self) -> i32 {
        return self.z.clone();
    }
    

    pub fn getTypesAllowedList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.typesAllowedList.clone();
    }
    

    pub fn setTypesAllowedList(&mut self, mut typesAllowedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        self.typesAllowedList = typesAllowedList.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            typesAllowedList: None,
            x: 0,
            y: 0,
            z: 0,
        }
    }
}
pub trait RelativeRelationshipDyn: std::any::Any {
    fn as_RelativeRelationship(&self) -> &RelativeRelationship;
    fn as_RelativeRelationship_mut(&mut self) -> &mut RelativeRelationship;
    fn getX(&mut self) -> i32 { RelativeRelationship::getX(self.as_RelativeRelationship_mut()) }
    fn getY(&mut self) -> i32 { RelativeRelationship::getY(self.as_RelativeRelationship_mut()) }
    fn getZ(&mut self) -> i32 { RelativeRelationship::getZ(self.as_RelativeRelationship_mut()) }
    fn getTypesAllowedList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { RelativeRelationship::getTypesAllowedList(self.as_RelativeRelationship_mut()) }
    fn setTypesAllowedList(&mut self, mut typesAllowedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { RelativeRelationship::setTypesAllowedList(self.as_RelativeRelationship_mut(), typesAllowedList) }
}
impl RelativeRelationshipDyn for RelativeRelationship {
    fn as_RelativeRelationship(&self) -> &RelativeRelationship { self }
    fn as_RelativeRelationship_mut(&mut self) -> &mut RelativeRelationship { self }
}


