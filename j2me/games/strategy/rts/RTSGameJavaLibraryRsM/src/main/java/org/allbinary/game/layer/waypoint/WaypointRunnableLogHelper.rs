// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.game.layer.waypoint
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::layer::PathFindingLayerInterface::PathFindingLayerInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct WaypointRunnableLogHelper {
}

pub static WaypointRunnableLogHelper_instance: crate::JavaStatic<Option<Rc<RefCell<dyn WaypointRunnableLogHelperDyn>>>> = crate::JavaStatic::new(|| WaypointRunnableLogHelper::new().map(|reference| reference as Rc<RefCell<dyn WaypointRunnableLogHelperDyn>>));

impl WaypointRunnableLogHelper {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn WaypointRunnableLogHelperDyn>>> {
        return WaypointRunnableLogHelper_instance.with(Clone::clone).clone();
    }
    

    pub fn start(&mut self, mut pathFindingLayerInterface: Option<Rc<RefCell<dyn PathFindingLayerInterface>>>) {
    }
    

    pub fn end(&mut self, mut pathFindingLayerInterface: Option<Rc<RefCell<dyn PathFindingLayerInterface>>>) {
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait WaypointRunnableLogHelperDyn: std::any::Any {
    fn as_WaypointRunnableLogHelper(&self) -> &WaypointRunnableLogHelper;
    fn as_WaypointRunnableLogHelper_mut(&mut self) -> &mut WaypointRunnableLogHelper;
    fn start(&mut self, mut pathFindingLayerInterface: Option<Rc<RefCell<dyn PathFindingLayerInterface>>>) { WaypointRunnableLogHelper::start(self.as_WaypointRunnableLogHelper_mut(), pathFindingLayerInterface) }
    fn end(&mut self, mut pathFindingLayerInterface: Option<Rc<RefCell<dyn PathFindingLayerInterface>>>) { WaypointRunnableLogHelper::end(self.as_WaypointRunnableLogHelper_mut(), pathFindingLayerInterface) }
}
impl WaypointRunnableLogHelperDyn for WaypointRunnableLogHelper {
    fn as_WaypointRunnableLogHelper(&self) -> &WaypointRunnableLogHelper { self }
    fn as_WaypointRunnableLogHelper_mut(&mut self) -> &mut WaypointRunnableLogHelper { self }
}


