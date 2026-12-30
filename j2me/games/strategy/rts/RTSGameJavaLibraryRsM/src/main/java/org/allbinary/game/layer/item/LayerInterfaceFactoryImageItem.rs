// 
// AllBinary Open License Version 1 
// Copyright (c) 2003 AllBinary 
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
// package org.allbinary.game.layer.item
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItem;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::layer::LayerInterfaceFactoryInterface::LayerInterfaceFactoryInterface;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerInterfaceFactoryImageItem {
    pub base: ABCustomImageItem,
    pub animationArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>,
    pub layerInterfaceFactoryInterface: Option<Rc<RefCell<dyn LayerInterfaceFactoryInterface>>>,
}

impl crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface for LayerInterfaceFactoryImageItem {
}
impl crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface for LayerInterfaceFactoryImageItem {
    fn setOwner(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>>) { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::setOwner(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self), p1) }
    fn getMinimumWidth(&mut self) -> i32 { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::getMinimumWidth(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self)) }
    fn getMinimumHeight(&mut self) -> i32 { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::getMinimumHeight(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self)) }
    fn getLabel(&mut self) -> String { crate::org::microemu::graphics::form::item::CustomItem::CustomItem::getLabel(crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn::as_CustomItem_mut(self)) }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn paintUnselected(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::paintUnselected(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self), p1, p2, p3) }
}

impl LayerInterfaceFactoryImageItem {
    

    pub fn new_struct(mut label: String, mut img: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut layout: i32, mut altText: String, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>, mut layerInterfaceFactoryInterface: Option<Rc<RefCell<dyn LayerInterfaceFactoryInterface>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(label, img, layout, altText, basicColor, animationArray, layerInterfaceFactoryInterface);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut label: String, mut img: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut layout: i32, mut altText: String, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>, mut layerInterfaceFactoryInterface: Option<Rc<RefCell<dyn LayerInterfaceFactoryInterface>>>) {
        let this: &mut Self = self;
    this.base.init_struct(label.clone(), img.clone(), layout.clone(), altText.clone(), basicColor.clone(), 0);
        // super(...) is in the struct literal above
        this.animationArray = animationArray.clone();
        this.layerInterfaceFactoryInterface = layerInterfaceFactoryInterface.clone();
    }

    pub fn new(mut label: String, mut img: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut layout: i32, mut altText: String, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut animationArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>>, mut layerInterfaceFactoryInterface: Option<Rc<RefCell<dyn LayerInterfaceFactoryInterface>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(label, img, layout, altText, basicColor, animationArray, layerInterfaceFactoryInterface);
        this
    }
    

    pub fn getLayerInterfaceFactoryInterface(&mut self) -> Option<Rc<RefCell<dyn LayerInterfaceFactoryInterface>>> {
        return self.layerInterfaceFactoryInterface.clone();
    }
    

    pub fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) {
        { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); self.base.paintXY(java_arguments.0, java_arguments.1, java_arguments.2) };
        {
            let mut index: i32 = (self.animationArray.len() as i32).clone();
            while { index -= 1; index } >= 0 {
            { let java_arguments = (graphics.clone(), x.clone(), y.clone(),); crate::org::allbinary::animation::Animation::AnimationDyn::paintXY(jcall!(self.animationArray[(index) as usize]), java_arguments.0, java_arguments.1, java_arguments.2) };
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " LayerInterfaceFactoryImageItem ABCustomImageItem CustomImageItem ImageItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " LayerInterfaceFactoryImageItem ABCustomImageItem CustomImageItem ImageItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " LayerInterfaceFactoryImageItem ABCustomImageItem CustomImageItem ImageItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " LayerInterfaceFactoryImageItem ABCustomImageItem CustomImageItem ImageItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " LayerInterfaceFactoryImageItem ABCustomImageItem CustomImageItem ImageItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " LayerInterfaceFactoryImageItem ABCustomImageItem CustomImageItem ImageItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ABCustomImageItem::default_struct(),
            animationArray: Vec::new(),
            layerInterfaceFactoryInterface: None,
        }
    }
}
impl std::ops::Deref for LayerInterfaceFactoryImageItem {
    type Target = ABCustomImageItem;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for LayerInterfaceFactoryImageItem {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItemDyn for LayerInterfaceFactoryImageItem {
    fn as_ABCustomImageItem(&self) -> &crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItem { &self.base }
    fn as_ABCustomImageItem_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::item::ABCustomImageItem::ABCustomImageItem { &mut self.base }
}
impl crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn for LayerInterfaceFactoryImageItem {
    fn as_ABCustomItem(&self) -> &crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem { &self.base.base.base.base }
    fn as_ABCustomItem_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem { &mut self.base.base.base.base }
    fn paintXY(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut x: i32, mut y: i32) { Self::paintXY(self, graphics, x, y) }
    fn paintUnselected(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::paintUnselected(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self), p1, p2, p3) }
}
impl crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn for LayerInterfaceFactoryImageItem {
    fn as_CustomImageItem(&self) -> &crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem { &self.base.base }
    fn as_CustomImageItem_mut(&mut self) -> &mut crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem { &mut self.base.base }
}
impl crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn for LayerInterfaceFactoryImageItem {
    fn as_ImageItem(&self) -> &crate::org::microemu::graphics::form::item::ImageItem::ImageItem { &self.base.base.base }
    fn as_ImageItem_mut(&mut self) -> &mut crate::org::microemu::graphics::form::item::ImageItem::ImageItem { &mut self.base.base.base }
}
impl crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn for LayerInterfaceFactoryImageItem {
    fn as_CustomItem(&self) -> &crate::org::microemu::graphics::form::item::CustomItem::CustomItem { &self.base.base.base.base.base }
    fn as_CustomItem_mut(&mut self) -> &mut crate::org::microemu::graphics::form::item::CustomItem::CustomItem { &mut self.base.base.base.base.base }
    fn getLayout(&mut self) -> i32 { crate::org::microemu::graphics::form::item::ImageItem::ImageItem::getLayout(crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn::as_ImageItem_mut(self)) }
    fn getMinimumHeight(&mut self) -> i32 { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::getMinimumHeight(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self)) }
    fn getMinimumWidth(&mut self) -> i32 { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::getMinimumWidth(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self)) }
    fn setLayout(&mut self, p1: i32) { crate::org::microemu::graphics::form::item::ImageItem::ImageItem::setLayout(crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn::as_ImageItem_mut(self), p1) }
    fn getHeight(&mut self) -> i32 { crate::org::microemu::graphics::form::item::ImageItem::ImageItem::getHeight(crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn::as_ImageItem_mut(self)) }
    fn setOwner(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>>) { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::setOwner(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self), p1) }
    fn traverse(&mut self, p1: i32, p2: i32, p3: i32, p4: bool) -> i32 { crate::org::microemu::graphics::form::item::ImageItem::ImageItem::traverse(crate::org::microemu::graphics::form::item::ImageItem::ImageItemDyn::as_ImageItem_mut(self), p1, p2, p3, p4) }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for LayerInterfaceFactoryImageItem {
    fn updateMeasurement(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItem::updateMeasurement(crate::org::microemu::graphics::form::item::CustomImageItem::CustomImageItemDyn::as_CustomImageItem_mut(self), p1) }
}


