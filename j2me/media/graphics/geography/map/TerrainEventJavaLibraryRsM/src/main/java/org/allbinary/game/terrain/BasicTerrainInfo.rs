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
// package org.allbinary.game.terrain
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::math::Angle::Angle;
use crate::org::allbinary::math::AngleFactory::AngleFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicTerrainInfo {
    pub angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>,
}

pub static BasicTerrainInfo_NULL_BASIC_TERRAIN_INFO: crate::JavaStatic<Option<Rc<RefCell<BasicTerrainInfo>>>> = crate::JavaStatic::new(|| BasicTerrainInfo::new({ let java_argument = ({ let java_field = jcall!(AngleFactory::getInstance()).NOT_ANGLE.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>); java_argument }));

impl BasicTerrainInfo {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) -> Self {
        let mut this = Self {
            angle: None,
        };
        this.angle = angle.clone();
        this
    }

    pub fn new(mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(angle))))
    }
    

    pub fn getAngle(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>> {
        return self.angle.clone();
    }
    

    pub fn setAngle(&mut self, mut angle: Option<Rc<RefCell<dyn crate::org::allbinary::math::Angle::AngleDyn>>>) {
        self.angle = angle.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            angle: None,
        }
    }
}

