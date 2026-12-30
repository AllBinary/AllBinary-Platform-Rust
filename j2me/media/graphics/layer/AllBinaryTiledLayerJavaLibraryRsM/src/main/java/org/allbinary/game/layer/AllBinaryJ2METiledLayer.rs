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
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::game::TiledLayer::TiledLayer;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use super::AllBinaryTiledLayer::AllBinaryTiledLayer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryJ2METiledLayer {
    pub base: AllBinaryTiledLayer,
    pub tiledLayerP: Option<Rc<RefCell<TiledLayer>>>,
    pub debugColor: i32,
    pub font2: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>,
}

impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for AllBinaryJ2METiledLayer {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer::paintThreed(crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::as_AllBinaryTiledLayer_mut(self), p1) }
}

impl AllBinaryJ2METiledLayer {
    

    pub fn new_struct(mut dataId: Option<i32>, mut tiledLayer: Option<Rc<RefCell<TiledLayer>>>, mut mapTwoDArray: Vec<Vec<i32>>, mut debugColor: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(dataId, tiledLayer, mapTwoDArray, debugColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut dataId: Option<i32>, mut tiledLayer: Option<Rc<RefCell<TiledLayer>>>, mut mapTwoDArray: Vec<Vec<i32>>, mut debugColor: i32) {
        let this: &mut Self = self;
    this.base.init_struct(dataId.clone(), { let java_argument = { let java_arguments = (); crate::javax::microedition::lcdui::game::Layer::LayerDyn::getWidth(jcall!(tiledLayer)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::javax::microedition::lcdui::game::Layer::LayerDyn::getHeight(jcall!(tiledLayer)) }; java_argument }, { let java_argument = jcall!(tiledLayer).getCellWidth(); java_argument }, { let java_argument = jcall!(tiledLayer).getCellHeight(); java_argument });
        this.font2 = Font::getFont(crate::javax::microedition::lcdui::Font::Font_FACE_SYSTEM.with(Clone::clone).clone(), crate::javax::microedition::lcdui::Font::Font_STYLE_PLAIN.with(Clone::clone).clone(), 4);
        // super(...) is in the struct literal above
        this.tiledLayerP = tiledLayer.clone();
        this.debugColor = debugColor.clone();
        { let java_arguments = (mapTwoDArray.clone(),); crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::setCells(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::AllBinaryJ2METiledLayer::AllBinaryJ2METiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
    }

    pub fn new(mut dataId: Option<i32>, mut tiledLayer: Option<Rc<RefCell<TiledLayer>>>, mut mapTwoDArray: Vec<Vec<i32>>, mut debugColor: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(dataId, tiledLayer, mapTwoDArray, debugColor);
        this
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(),); crate::javax::microedition::lcdui::game::Layer::LayerDyn::paint(jcall!(self.tiledLayerP), java_arguments.0) };
    }
    

    pub fn paintDebug(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = { let java_arguments = (); crate::javax::microedition::lcdui::Graphics::GraphicsDyn::getFont(jcall!(graphics)) };
        jcall!(graphics).setFont(self.font2.clone());
        jcall!(graphics).setColor(self.debugColor.clone());
        let mut x: i32 = jcall!(self.tiledLayerP).getX();
        let mut y: i32 = jcall!(self.tiledLayerP).getY();
        let mut firstColumn: i32 = 0;
        let mut firstRow: i32 = 0;
        let mut totalColumns: i32 = jcall!(self.tiledLayerP).getColumns();
        let mut totalRows: i32 = jcall!(self.tiledLayerP).getRows();
        let mut x0: i32 = x.clone();
        let mut tile: i32 = 0;
        let mut tileHeight: i32 = jcall!(self.tiledLayerP).getCellHeight();
        let mut tileWidth: i32 = jcall!(self.tiledLayerP).getCellWidth();
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        {
            let mut rowIndex: i32 = firstRow.clone();
            while rowIndex < totalRows {
            x = x0.clone();
            {
                let mut columnIndex: i32 = firstColumn.clone();
                while columnIndex < totalColumns {
                    'java_next_N66375: {
                tile = { let java_value = (jcall!(self.tiledLayerP).getCell(columnIndex.clone(), rowIndex.clone())).clone(); java_value };
                if tile < 0 {
                    tile = { let java_value = (jcall!(self.tiledLayerP).getAnimatedTile(tile.clone())).clone(); java_value };
                }
                if tile == 0 {
                    break 'java_next_N66375;
                }
                tile -= 1;
                { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
                { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = jcall!(stringMaker).appendint(columnIndex.clone()).append(({ let java_field = jcall!(commonSeps).COMMA.clone(); java_field }).clone()).appendint(rowIndex.clone()).append(({ let java_field = jcall!(commonSeps).COLON.clone(); java_field }).clone()).appendint(tile.clone()).toString(); java_argument }, x + 5, y + 10, 0,); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
                    }
                columnIndex += 1;
                x += tileWidth.clone();
                }
            }
            rowIndex += 1;
            y += tileHeight.clone();
            }
        }
        jcall!(graphics).setFont(font.clone());
    }
    

    pub fn moveDXY(&mut self, mut dx: i32, mut dy: i32) {
        jcall!(self.tiledLayerP).r#move(dx.clone(), dy.clone());
        { let java_arguments = (-dx, -dy,); self.base.moveDXY(java_arguments.0, java_arguments.1) };
    }
    

    pub fn setPosition(&mut self, mut x: i32, mut y: i32, mut z: i32) {
        jcall!(self.tiledLayerP).setPosition(x.clone(), y.clone());
        { let java_arguments = (-x, -y, z.clone(),); self.base.setPosition(java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn getTiledLayer(&mut self) -> Option<Rc<RefCell<TiledLayer>>> {
        return self.tiledLayerP.clone();
    }
    

    pub fn getCellWidth(&mut self) -> i32 {
        return jcall!(self.tiledLayerP).getCellWidth();
    }
    

    pub fn getCellHeight(&mut self) -> i32 {
        return jcall!(self.tiledLayerP).getCellHeight();
    }
    

    pub fn getCell(&mut self, mut col: i32, mut row: i32) -> i32 {
        return jcall!(self.tiledLayerP).getCell(col.clone(), row.clone());
    }
    

    pub fn getColumns(&mut self) -> i32 {
        return jcall!(self.tiledLayerP).getColumns();
    }
    

    pub fn getRows(&mut self) -> i32 {
        return jcall!(self.tiledLayerP).getRows();
    }
    

    pub fn setCell(&mut self, mut col: i32, mut row: i32, mut index: i32) {
        jcall!(self.tiledLayerP).setCell(col.clone(), row.clone(), index.clone());
    }
    

    pub fn getAnimatedTile(&mut self, mut animationTileIndex: i32) -> i32 {
        return jcall!(self.tiledLayerP).getAnimatedTile(animationTileIndex.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryJ2METiledLayer AllBinaryTiledLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::AllBinaryJ2METiledLayer::AllBinaryJ2METiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryJ2METiledLayer::AllBinaryJ2METiledLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryJ2METiledLayer AllBinaryTiledLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryJ2METiledLayer AllBinaryTiledLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: AllBinaryTiledLayer::default_struct(),
            tiledLayerP: None,
            debugColor: 0,
            font2: None,
        }
    }
}
impl std::ops::Deref for AllBinaryJ2METiledLayer {
    type Target = AllBinaryTiledLayer;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryJ2METiledLayer {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinaryJ2METiledLayerDyn: crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn {
    fn as_AllBinaryJ2METiledLayer(&self) -> &AllBinaryJ2METiledLayer;
    fn as_AllBinaryJ2METiledLayer_mut(&mut self) -> &mut AllBinaryJ2METiledLayer;
    fn paintDebug(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { AllBinaryJ2METiledLayer::paintDebug(self.as_AllBinaryJ2METiledLayer_mut(), graphics) }
    fn getTiledLayer(&mut self) -> Option<Rc<RefCell<TiledLayer>>> { AllBinaryJ2METiledLayer::getTiledLayer(self.as_AllBinaryJ2METiledLayer_mut()) }
}
impl AllBinaryJ2METiledLayerDyn for AllBinaryJ2METiledLayer {
    fn as_AllBinaryJ2METiledLayer(&self) -> &AllBinaryJ2METiledLayer { self }
    fn as_AllBinaryJ2METiledLayer_mut(&mut self) -> &mut AllBinaryJ2METiledLayer { self }
}

impl crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn for AllBinaryJ2METiledLayer {
    fn as_AllBinaryTiledLayer(&self) -> &crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer { &self.base }
    fn as_AllBinaryTiledLayer_mut(&mut self) -> &mut crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer { &mut self.base }
    fn getCellWidth(&mut self) -> i32 { Self::getCellWidth(self) }
    fn getCellHeight(&mut self) -> i32 { Self::getCellHeight(self) }
    fn getCell(&mut self, mut col: i32, mut row: i32) -> i32 { Self::getCell(self, col, row) }
    fn getColumns(&mut self) -> i32 { Self::getColumns(self) }
    fn getRows(&mut self) -> i32 { Self::getRows(self) }
    fn setCell(&mut self, mut col: i32, mut row: i32, mut index: i32) { Self::setCell(self, col, row, index) }
    fn getAnimatedTile(&mut self, mut animationTileIndex: i32) -> i32 { Self::getAnimatedTile(self, animationTileIndex) }
}
impl crate::org::allbinary::layer::Layer::LayerDyn for AllBinaryJ2METiledLayer {
    fn as_Layer(&self) -> &crate::org::allbinary::layer::Layer::Layer { &self.base.base }
    fn as_Layer_mut(&mut self) -> &mut crate::org::allbinary::layer::Layer::Layer { &mut self.base.base }
    fn setPosition(&mut self, mut x: i32, mut y: i32, mut z: i32) { Self::setPosition(self, x, y, z) }
    fn moveDXY(&mut self, mut dx: i32, mut dy: i32) { Self::moveDXY(self, dx, dy) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for AllBinaryJ2METiledLayer {
    fn getName(&mut self) -> String { crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer::getName(crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn::as_AllBinaryTiledLayer_mut(self)) }
}


