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
// package org.allbinary.game.layer.geographic.map
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::CellPositionsUtil::CellPositionsUtil;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerCoveringCellPositionsUtil {
    pub cellPositionsUtil: Option<Rc<RefCell<CellPositionsUtil>>>,
}

pub static LayerCoveringCellPositionsUtil_instance: crate::JavaStatic<Option<Rc<RefCell<LayerCoveringCellPositionsUtil>>>> = crate::JavaStatic::new(|| LayerCoveringCellPositionsUtil::new());

impl LayerCoveringCellPositionsUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            cellPositionsUtil: None,
        };
        this.cellPositionsUtil = CellPositionsUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LayerCoveringCellPositionsUtil>>> {
        return LayerCoveringCellPositionsUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn getAllXY(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut x: i32, mut y: i32, mut reusableList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut topLeftGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = (x.clone(), y.clone(),); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXY(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        return self.getAll(geographicMapInterface.clone(), topLeftGeographicMapCellPosition.clone(), layerInterface.clone(), reusableList.clone());
    }
    

    // throws Exception
    pub fn getAll(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut topLeftGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut reusableList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(reusableList)) };
        let mut columns: i32 = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(layerInterface)) }; java_value }) / jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(geographicMapInterface)) }).getCellWidth();
        let mut rows: i32 = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(layerInterface)) }; java_value }) / jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(geographicMapInterface)) }).getCellHeight();
        if columns == 0 {
            columns = 1;
        }
        if rows == 0 {
            rows = 1;
        }
        return jcall!(self.cellPositionsUtil).getAll(geographicMapInterface.clone(), topLeftGeographicMapCellPosition.clone(), columns.clone(), rows.clone(), reusableList.clone());
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            cellPositionsUtil: None,
        }
    }
}

