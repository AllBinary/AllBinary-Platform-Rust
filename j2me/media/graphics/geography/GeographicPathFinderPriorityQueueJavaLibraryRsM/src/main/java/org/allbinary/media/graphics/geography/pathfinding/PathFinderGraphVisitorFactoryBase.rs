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
// package org.allbinary.media.graphics.geography.pathfinding
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::java::lang::RuntimeException::*;
use super::PathFinderGraphVisitorBase::PathFinderGraphVisitorBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct PathFinderGraphVisitorFactoryBase {
}


impl PathFinderGraphVisitorFactoryBase {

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
    

    pub fn getInstance(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::pathfinding::PathFinderGraphVisitorBase::PathFinderGraphVisitorBaseDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
}
pub trait PathFinderGraphVisitorFactoryBaseDyn: std::any::Any {
    fn as_PathFinderGraphVisitorFactoryBase(&self) -> &PathFinderGraphVisitorFactoryBase;
    fn as_PathFinderGraphVisitorFactoryBase_mut(&mut self) -> &mut PathFinderGraphVisitorFactoryBase;
    fn getInstance(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::pathfinding::PathFinderGraphVisitorBase::PathFinderGraphVisitorBaseDyn>>> { PathFinderGraphVisitorFactoryBase::getInstance(self.as_PathFinderGraphVisitorFactoryBase_mut(), geographicMapInterface) }
}
impl PathFinderGraphVisitorFactoryBaseDyn for PathFinderGraphVisitorFactoryBase {
    fn as_PathFinderGraphVisitorFactoryBase(&self) -> &PathFinderGraphVisitorFactoryBase { self }
    fn as_PathFinderGraphVisitorFactoryBase_mut(&mut self) -> &mut PathFinderGraphVisitorFactoryBase { self }
}


