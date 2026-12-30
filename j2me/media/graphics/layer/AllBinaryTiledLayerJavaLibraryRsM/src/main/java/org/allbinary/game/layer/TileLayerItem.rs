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
use crate::javax::microedition::lcdui::Screen::Screen;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use super::AllBinaryTiledLayer::AllBinaryTiledLayer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TileLayerItem {
    pub base: ABCustomItem,
    pub tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>,
}

impl ABCustomItemInterface for TileLayerItem {
}
impl crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface for TileLayerItem {
    fn setOwner(&mut self, mut owner: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>>) { Self::setOwner(self, owner) }
    fn getMinimumWidth(&mut self) -> i32 { Self::getMinimumWidth(self) }
    fn getMinimumHeight(&mut self) -> i32 { Self::getMinimumHeight(self) }
    fn getLabel(&mut self) -> String { Self::getLabel(self) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn paintUnselected(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintUnselected(self, graphics, x, y) }
}

impl TileLayerItem {
    

    pub fn new_struct(mut label: String, mut tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>, mut layout: i32, mut altText: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut this = Self {
            base: ABCustomItem::new_struct(label.clone(), backgroundBasicColor.clone(), foregroundBasicColor.clone()),
            tiledLayer: None,
        };
        // super(...) is in the struct literal above
        this.tiledLayer = tiledLayer.clone();
        this
    }

    pub fn new(mut label: String, mut tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>, mut layout: i32, mut altText: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(label, tiledLayer, layout, altText, backgroundBasicColor, foregroundBasicColor)))))
    }
    

    pub fn setOwner(&mut self, mut owner: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>>) {
    }
    

    pub fn getMinimumWidth(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(self.tiledLayer)) };
    }
    

    pub fn getMinimumHeight(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(self.tiledLayer)) };
    }
    

    pub fn getMinContentHeight(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(self.tiledLayer)) };
    }
    

    pub fn getMinContentWidth(&mut self) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(self.tiledLayer)) };
    }
    

    pub fn getPrefContentHeight(&mut self, mut width: i32) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(self.tiledLayer)) };
    }
    

    pub fn getPrefContentWidth(&mut self, mut height: i32) -> i32 {
        return { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(self.tiledLayer)) };
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        { let java_arguments = (x.clone(), y.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getZP(jcall!(self.tiledLayer)) }; java_argument },); crate::org::allbinary::layer::Layer::LayerDyn::setPosition(jcall!(self.tiledLayer), java_arguments.0, java_arguments.1, java_arguments.2) };
        { let java_arguments = (graphics.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::paint(jcall!(self.tiledLayer), java_arguments.0) };
    }
    

    pub fn paintUnselected(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
    }
    

    pub fn getLabel(&mut self) -> String {
        return self.base.getLabel();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ABCustomItemInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ABCustomItemInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TileLayerItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TileLayerItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " TileLayerItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ABCustomItem::default_struct(),
            tiledLayer: None,
        }
    }
}
impl std::ops::Deref for TileLayerItem {
    type Target = ABCustomItem;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TileLayerItem {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn for TileLayerItem {
    fn as_ABCustomItem(&self) -> &crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem { &self.base }
    fn as_ABCustomItem_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem { &mut self.base }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn paintUnselected(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintUnselected(self, graphics, x, y) }
}
impl crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn for TileLayerItem {
    fn as_CustomItem(&self) -> &crate::org::microemu::graphics::form::item::CustomItem::CustomItem { &self.base.base }
    fn as_CustomItem_mut(&mut self) -> &mut crate::org::microemu::graphics::form::item::CustomItem::CustomItem { &mut self.base.base }
    fn getLabel(&mut self) -> String { Self::getLabel(self) }
    fn getMinimumHeight(&mut self) -> i32 { Self::getMinimumHeight(self) }
    fn getMinimumWidth(&mut self) -> i32 { Self::getMinimumWidth(self) }
    fn setOwner(&mut self, mut owner: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>>) { Self::setOwner(self, owner) }
}


