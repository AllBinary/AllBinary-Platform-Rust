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
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct LayerPartialCellPositionsUtil {
}

pub static LayerPartialCellPositionsUtil_instance: crate::JavaStatic<Option<Rc<RefCell<LayerPartialCellPositionsUtil>>>> = crate::JavaStatic::new(|| LayerPartialCellPositionsUtil::new());

impl LayerPartialCellPositionsUtil {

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
    

    // throws Exception
    pub fn getAll(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut reusableList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(reusableList)) };
        let mut topLeftGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) }; java_argument },); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        let mut topRightGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(layerInterface)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) }; java_argument },); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        let mut bottomLeftGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) }; java_argument }, ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(layerInterface)) },); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        let mut bottomRightGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(layerInterface)) }; java_argument }, ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(layerInterface)) },); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        if !match (&topLeftGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(topLeftGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        if !match (&topRightGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && !match (&topLeftGeographicMapCellPosition, &topRightGeographicMapCellPosition) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(topRightGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        if !match (&bottomLeftGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && !jcall!(reusableList).contains(crate::java::lang::JavaSelf::java_box_reference(bottomLeftGeographicMapCellPosition.clone())) {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(bottomLeftGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        if !match (&bottomRightGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && !jcall!(reusableList).contains(crate::java::lang::JavaSelf::java_box_reference(bottomRightGeographicMapCellPosition.clone())) {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(bottomRightGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        return reusableList.clone();
    }
    

    // throws Exception
    pub fn getAllDXY(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut dx: i32, mut dy: i32, mut reusableList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(reusableList)) };
        let mut topLeftGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) } + dx; java_argument }, { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) } + dy,); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        let mut topRightGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(layerInterface)) } + dx; java_argument }, { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) } + dy,); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        let mut bottomLeftGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) } + dx; java_argument }, ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(layerInterface)) } + dy,); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        let mut bottomRightGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = ({ let java_argument = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(layerInterface)) } + dx; java_argument }, ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layerInterface)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(layerInterface)) } + dy,); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        if !match (&topLeftGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(topLeftGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        if !match (&topRightGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && !match (&topLeftGeographicMapCellPosition, &topRightGeographicMapCellPosition) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(topRightGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        if !match (&bottomLeftGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && !jcall!(reusableList).contains(crate::java::lang::JavaSelf::java_box_reference(bottomLeftGeographicMapCellPosition.clone())) {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(bottomLeftGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        if !match (&bottomRightGeographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } && !jcall!(reusableList).contains(crate::java::lang::JavaSelf::java_box_reference(bottomRightGeographicMapCellPosition.clone())) {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(bottomRightGeographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(reusableList), java_arguments.0) };
        }
        return reusableList.clone();
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LayerPartialCellPositionsUtil>>> {
        return LayerPartialCellPositionsUtil_instance.with(Clone::clone).clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

