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
// package org.allbinary.media.graphics.geography.map
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::CellPosition::CellPosition;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GeographicMapCellPosition {
    pub base: CellPosition,
    pub point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub midPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
}


impl GeographicMapCellPosition {
    

    pub fn new_struct(mut column: i32, mut row: i32, mut columns: i32, mut rows: i32, mut width: i32, mut height: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(column, row, columns, rows, width, height);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut column: i32, mut row: i32, mut columns: i32, mut rows: i32, mut width: i32, mut height: i32) {
        let this: &mut Self = self;
    this.base = CellPosition::new_struct(column.clone(), row.clone(), columns.clone(), rows.clone());
        // super(...) is in the struct literal above
        let mut x: i32 = { let java_arguments = (); crate::org::allbinary::graphics::CellPosition::CellPositionDyn::getColumn(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) } * width;
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::graphics::CellPosition::CellPositionDyn::getRow(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) } * height;
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        this.point = { let java_value = (jcall!(pointFactory).createXY(x.clone(), y.clone())).clone(); java_value };
        this.midPoint = { let java_value = (jcall!(pointFactory).createXY(x + (width >> 1), y + (height >> 1))).clone(); java_value };
    }

    pub fn new(mut column: i32, mut row: i32, mut columns: i32, mut rows: i32, mut width: i32, mut height: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(column, row, columns, rows, width, height);
        this
    }
    

    pub fn getPoint(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return self.point.clone();
    }
    

    pub fn getMidPoint(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return self.midPoint.clone();
    }
    

    pub fn setMidPoint(&mut self, mut midPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) {
        self.midPoint = midPoint.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GeographicMapCellPosition CellPosition V ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graph::V::VDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graph::V::VDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GeographicMapCellPosition CellPosition V ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graph::V::VDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graph::V::VDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " GeographicMapCellPosition CellPosition V ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graph::V::VDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graph::V::VDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CellPosition::default_struct(),
            point: None,
            midPoint: None,
        }
    }
}
impl std::ops::Deref for GeographicMapCellPosition {
    type Target = CellPosition;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GeographicMapCellPosition {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait GeographicMapCellPositionDyn: crate::org::allbinary::graphics::CellPosition::CellPositionDyn {
    fn as_GeographicMapCellPosition(&self) -> &GeographicMapCellPosition;
    fn as_GeographicMapCellPosition_mut(&mut self) -> &mut GeographicMapCellPosition;
    fn getPoint(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> { GeographicMapCellPosition::getPoint(self.as_GeographicMapCellPosition_mut()) }
    fn getMidPoint(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> { GeographicMapCellPosition::getMidPoint(self.as_GeographicMapCellPosition_mut()) }
    fn setMidPoint(&mut self, mut midPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) { GeographicMapCellPosition::setMidPoint(self.as_GeographicMapCellPosition_mut(), midPoint) }
}
impl GeographicMapCellPositionDyn for GeographicMapCellPosition {
    fn as_GeographicMapCellPosition(&self) -> &GeographicMapCellPosition { self }
    fn as_GeographicMapCellPosition_mut(&mut self) -> &mut GeographicMapCellPosition { self }
}

impl crate::org::allbinary::graphics::CellPosition::CellPositionDyn for GeographicMapCellPosition {
    fn as_CellPosition(&self) -> &crate::org::allbinary::graphics::CellPosition::CellPosition { &self.base }
    fn as_CellPosition_mut(&mut self) -> &mut crate::org::allbinary::graphics::CellPosition::CellPosition { &mut self.base }
}
impl crate::org::allbinary::graph::V::VDyn for GeographicMapCellPosition {
    fn as_V(&self) -> &crate::org::allbinary::graph::V::V { &self.base.base }
    fn as_V_mut(&mut self) -> &mut crate::org::allbinary::graph::V::V { &mut self.base.base }
    fn getId(&mut self) -> i32 { crate::org::allbinary::graphics::CellPosition::CellPosition::getId(crate::org::allbinary::graphics::CellPosition::CellPositionDyn::as_CellPosition_mut(self)) }
}


