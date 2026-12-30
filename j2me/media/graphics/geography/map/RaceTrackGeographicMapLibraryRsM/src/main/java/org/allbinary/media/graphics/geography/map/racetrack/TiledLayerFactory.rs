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
// package org.allbinary.media.graphics.geography.map.racetrack
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::game::TiledLayer::TiledLayer;
use super::RaceTrackData::RaceTrackData;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TiledLayerFactory {
}


impl TiledLayerFactory {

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
    

    pub fn getInstance(&mut self, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>) -> Option<Rc<RefCell<TiledLayer>>> {
        let mut mapArray: Vec<Vec<i32>> = jcall!(raceTrackData).getMapArray();
        return TiledLayer::new((mapArray[(0) as usize].len() as i32).clone(), (mapArray.len() as i32).clone(), { let java_argument = jcall!(raceTrackData).getTileSetImage(); java_argument }, { let java_argument = jcall!(raceTrackData).getCellWidth(); java_argument }, { let java_argument = jcall!(raceTrackData).getCellHeight(); java_argument });
    }
    

    pub fn getMiniInstance(&mut self, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>) -> Option<Rc<RefCell<TiledLayer>>> {
        let mut mapArray: Vec<Vec<i32>> = jcall!(raceTrackData).getMapArray();
        return TiledLayer::new((mapArray[(0) as usize].len() as i32).clone(), (mapArray.len() as i32).clone(), { let java_argument = jcall!(raceTrackData).getMiniTileSetImage(); java_argument }, { let java_argument = jcall!(raceTrackData).getMiniCellWidth(); java_argument }, { let java_argument = jcall!(raceTrackData).getMiniCellHeight(); java_argument });
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

