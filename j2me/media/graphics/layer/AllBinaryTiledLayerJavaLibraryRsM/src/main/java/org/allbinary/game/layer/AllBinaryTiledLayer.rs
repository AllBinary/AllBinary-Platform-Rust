// 
// AllBinary Open License Version 1 
// Copyright (c) 2006 AllBinary 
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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface;
use crate::org::allbinary::layer::Layer::Layer;
use crate::org::allbinary::layer::NamedInterface::NamedInterface;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryTiledLayer {
    pub base: Layer,
    pub cellWidth: i32,
    pub cellHeight: i32,
    pub halfWidth: i32,
    pub halfHeight: i32,
    pub halfCellWidth: i32,
    pub halfCellHeight: i32,
    pub dataId: Option<i32>,
}

impl NamedInterface for AllBinaryTiledLayer {
    fn getName(&mut self) -> String { Self::getName(self) }
}
impl PaintableInterface for AllBinaryTiledLayer {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}

impl AllBinaryTiledLayer {
    

    pub fn new_struct(mut dataId: Option<i32>, mut width: i32, mut height: i32, mut cellWidth: i32, mut cellHeight: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(dataId, width, height, cellWidth, cellHeight);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut dataId: Option<i32>, mut width: i32, mut height: i32, mut cellWidth: i32, mut cellHeight: i32) {
        let this: &mut Self = self;
    this.base.init_struct(0, 0);
        // super(...) is in the struct literal above
        this.dataId = dataId.clone();
        { let java_arguments = (width.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::setLayerWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (height.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::setLayerHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        this.base.setPosition(0, 0, 0);
        this.cellWidth = cellWidth.clone();
        this.cellHeight = cellHeight.clone();
        this.halfWidth = ({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) } >> 1);
        this.halfHeight = ({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) } >> 1);
        this.halfCellWidth = (cellWidth >> 1);
        this.halfCellHeight = (cellHeight >> 1);
    }

    pub fn new(mut dataId: Option<i32>, mut width: i32, mut height: i32, mut cellWidth: i32, mut cellHeight: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(dataId, width, height, cellWidth, cellHeight);
        this
    }
    

    pub fn setCells(&mut self, mut mapTwoDArray: Vec<Vec<i32>>) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Start: r: "));
        jcall!(stringBuffer).appendint((mapTwoDArray.len() as i32).clone());
        jcall!(stringBuffer).append(String::from(" c: "));
        jcall!(stringBuffer).appendint((mapTwoDArray[(0) as usize].len() as i32).clone());
        jcall!(stringBuffer).append(String::from(" rows: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getRows(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        jcall!(stringBuffer).append(String::from(" columns: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getColumns(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setCells"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut rows: i32 = { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getRows(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut columns: i32 = { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getColumns(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        for col in (0..columns) {
            for row in (0..rows) {
                { let java_arguments = (col.clone(), row.clone(), mapTwoDArray[(row) as usize][(col) as usize].clone(),); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::setCell(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
            }
        }
    }
    

    pub fn updateCells(&mut self, mut mapTwoDArray: Vec<Vec<i32>>, mut fromTileId: i32, mut toTileId: i32) {
        let mut rows: i32 = { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getRows(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut columns: i32 = { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getColumns(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        for col in (0..columns) {
            for row in (0..rows) {
                if fromTileId == mapTwoDArray[(row) as usize][(col) as usize] {
                    mapTwoDArray[(row) as usize][(col) as usize] = toTileId.clone();
                    { let java_arguments = (col.clone(), row.clone(), mapTwoDArray[(row) as usize][(col) as usize].clone(),); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::setCell(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
                }
            }
        }
    }
    

    pub fn getName(&mut self) -> String {
        return { let java_type: &str = &std::any::type_name::<Self>(); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } };
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn getX2(&mut self) -> i32 {
        return self.x + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getY2(&mut self) -> i32 {
        return self.y + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getZ2(&mut self) -> i32 {
        return (((((self.z) as i64) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getDepth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })) as i32);
    }
    

    pub fn getCellWidth(&mut self) -> i32 {
        return self.cellWidth.clone();
    }
    

    pub fn getCellHeight(&mut self) -> i32 {
        return self.cellHeight.clone();
    }
    

    pub fn getCell(&mut self, mut col: i32, mut row: i32) -> i32 {
        return -1;
    }
    

    pub fn getColumns(&mut self) -> i32 {
        return -1;
    }
    

    pub fn getRows(&mut self) -> i32 {
        return -1;
    }
    

    pub fn setCell(&mut self, mut col: i32, mut row: i32, mut tileIndex: i32) {
    }
    

    pub fn getHalfWidth(&mut self) -> i32 {
        return self.halfWidth.clone();
    }
    

    pub fn getHalfHeight(&mut self) -> i32 {
        return self.halfHeight.clone();
    }
    

    pub fn getDataId(&mut self) -> Option<i32> {
        return self.dataId.clone();
    }
    

    pub fn getHalfCellWidth(&mut self) -> i32 {
        return self.halfCellWidth.clone();
    }
    

    pub fn getHalfCellHeight(&mut self) -> i32 {
        return self.halfCellHeight.clone();
    }
    

    pub fn isOnTileLayer(&mut self, mut column: i32, mut row: i32) -> bool {
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getColumns(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } > column; java_value }) && { let java_arguments = (); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::getRows(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } > row && row >= 0 && column >= 0 {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn getAnimatedTile(&mut self, mut animationTileIndex: i32) -> i32 {
        return animationTileIndex.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryTiledLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryTiledLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Layer::default_struct(),
            cellWidth: 0,
            cellHeight: 0,
            halfWidth: 0,
            halfHeight: 0,
            halfCellWidth: 0,
            halfCellHeight: 0,
            dataId: None,
        }
    }
}
impl std::ops::Deref for AllBinaryTiledLayer {
    type Target = Layer;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryTiledLayer {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinaryTiledLayerDyn: crate::org::allbinary::layer::Layer::LayerDyn + crate::org::allbinary::layer::NamedInterface::NamedInterface {
    fn as_AllBinaryTiledLayer(&self) -> &AllBinaryTiledLayer;
    fn as_AllBinaryTiledLayer_mut(&mut self) -> &mut AllBinaryTiledLayer;
    fn setCells(&mut self, mut mapTwoDArray: Vec<Vec<i32>>) { AllBinaryTiledLayer::setCells(self.as_AllBinaryTiledLayer_mut(), mapTwoDArray) }
    fn updateCells(&mut self, mut mapTwoDArray: Vec<Vec<i32>>, mut fromTileId: i32, mut toTileId: i32) { AllBinaryTiledLayer::updateCells(self.as_AllBinaryTiledLayer_mut(), mapTwoDArray, fromTileId, toTileId) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { AllBinaryTiledLayer::paintThreed(self.as_AllBinaryTiledLayer_mut(), graphics) }
    fn getX2(&mut self) -> i32 { AllBinaryTiledLayer::getX2(self.as_AllBinaryTiledLayer_mut()) }
    fn getY2(&mut self) -> i32 { AllBinaryTiledLayer::getY2(self.as_AllBinaryTiledLayer_mut()) }
    fn getZ2(&mut self) -> i32 { AllBinaryTiledLayer::getZ2(self.as_AllBinaryTiledLayer_mut()) }
    fn getCellWidth(&mut self) -> i32 { AllBinaryTiledLayer::getCellWidth(self.as_AllBinaryTiledLayer_mut()) }
    fn getCellHeight(&mut self) -> i32 { AllBinaryTiledLayer::getCellHeight(self.as_AllBinaryTiledLayer_mut()) }
    fn getCell(&mut self, mut col: i32, mut row: i32) -> i32 { AllBinaryTiledLayer::getCell(self.as_AllBinaryTiledLayer_mut(), col, row) }
    fn getColumns(&mut self) -> i32 { AllBinaryTiledLayer::getColumns(self.as_AllBinaryTiledLayer_mut()) }
    fn getRows(&mut self) -> i32 { AllBinaryTiledLayer::getRows(self.as_AllBinaryTiledLayer_mut()) }
    fn setCell(&mut self, mut col: i32, mut row: i32, mut tileIndex: i32) { AllBinaryTiledLayer::setCell(self.as_AllBinaryTiledLayer_mut(), col, row, tileIndex) }
    fn getHalfWidth(&mut self) -> i32 { AllBinaryTiledLayer::getHalfWidth(self.as_AllBinaryTiledLayer_mut()) }
    fn getHalfHeight(&mut self) -> i32 { AllBinaryTiledLayer::getHalfHeight(self.as_AllBinaryTiledLayer_mut()) }
    fn getDataId(&mut self) -> Option<i32> { AllBinaryTiledLayer::getDataId(self.as_AllBinaryTiledLayer_mut()) }
    fn getHalfCellWidth(&mut self) -> i32 { AllBinaryTiledLayer::getHalfCellWidth(self.as_AllBinaryTiledLayer_mut()) }
    fn getHalfCellHeight(&mut self) -> i32 { AllBinaryTiledLayer::getHalfCellHeight(self.as_AllBinaryTiledLayer_mut()) }
    fn isOnTileLayer(&mut self, mut column: i32, mut row: i32) -> bool { AllBinaryTiledLayer::isOnTileLayer(self.as_AllBinaryTiledLayer_mut(), column, row) }
    fn getAnimatedTile(&mut self, mut animationTileIndex: i32) -> i32 { AllBinaryTiledLayer::getAnimatedTile(self.as_AllBinaryTiledLayer_mut(), animationTileIndex) }
}
impl AllBinaryTiledLayerDyn for AllBinaryTiledLayer {
    fn as_AllBinaryTiledLayer(&self) -> &AllBinaryTiledLayer { self }
    fn as_AllBinaryTiledLayer_mut(&mut self) -> &mut AllBinaryTiledLayer { self }
}

impl crate::org::allbinary::layer::Layer::LayerDyn for AllBinaryTiledLayer {
    fn as_Layer(&self) -> &crate::org::allbinary::layer::Layer::Layer { &self.base }
    fn as_Layer_mut(&mut self) -> &mut crate::org::allbinary::layer::Layer::Layer { &mut self.base }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
}


