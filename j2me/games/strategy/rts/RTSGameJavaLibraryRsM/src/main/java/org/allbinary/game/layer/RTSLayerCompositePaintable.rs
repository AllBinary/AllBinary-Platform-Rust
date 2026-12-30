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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use super::UpgradableRTSLayerHudPaintable::UpgradableRTSLayerHudPaintable;
use super::RTSLayer::RTSLayer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RTSLayerCompositePaintable {
    pub base: Paintable,
    pub upgradeCost: String,
    pub downGradeCost: String,
    pub UPGRADE: String,
    pub DOWNGRADE: String,
    pub upgradableRTSLayerHudPaintable: Option<Rc<RefCell<UpgradableRTSLayerHudPaintable>>>,
}


impl RTSLayerCompositePaintable {
    

    pub fn new_struct(mut upgradableRTSLayerHudPaintable: Option<Rc<RefCell<UpgradableRTSLayerHudPaintable>>>) -> Self {
        let mut this = Self {
            base: Paintable::new_struct(),
            upgradeCost: String::new(),
            downGradeCost: String::new(),
            UPGRADE: String::new(),
            DOWNGRADE: String::new(),
            upgradableRTSLayerHudPaintable: None,
        };
        this.upgradeCost = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.downGradeCost = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.UPGRADE = String::from("Up: $");
        this.DOWNGRADE = String::from("Down: $-");
        this.upgradableRTSLayerHudPaintable = upgradableRTSLayerHudPaintable.clone();
        this
    }

    pub fn new(mut upgradableRTSLayerHudPaintable: Option<Rc<RefCell<UpgradableRTSLayerHudPaintable>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(upgradableRTSLayerHudPaintable)))))
    }
    

    pub fn update(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) {
        if { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::isUpgradeable(jcall!(rtsLayer)) } {
            { let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(self.UPGRADE.clone()).appendint({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getUpgradeCost(jcall!(rtsLayer)) }; java_argument }).toString(); java_argument },); crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn::setUpgradeCost(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            { let java_arguments = (({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(),); crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn::setUpgradeCost(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
        if { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::isDowngradeable(jcall!(rtsLayer)) } {
            { let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(self.DOWNGRADE.clone()).appendint({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getDowngradeCost(jcall!(rtsLayer)) }; java_argument }).toString(); java_argument },); crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn::setDownGradeCost(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            { let java_arguments = (({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(),); crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn::setDownGradeCost(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn::getDownGradeCost(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, ({ let java_field = jcall!(self.upgradableRTSLayerHudPaintable).textX.clone(); java_field }).clone(), ({ let java_field = jcall!(self.upgradableRTSLayerHudPaintable).costY1.clone(); java_field }).clone(), 0,); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn::getUpgradeCost(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, ({ let java_field = jcall!(self.upgradableRTSLayerHudPaintable).textX.clone(); java_field }).clone(), ({ let java_field = jcall!(self.upgradableRTSLayerHudPaintable).costY.clone(); java_field }).clone(), 0,); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
    }
    

    pub fn setUpgradeCost(&mut self, mut upgradeCost: String) {
        self.upgradeCost = upgradeCost.clone();
    }
    

    pub fn getUpgradeCost(&mut self) -> String {
        return self.upgradeCost.clone();
    }
    

    pub fn setDownGradeCost(&mut self, mut downGradeCost: String) {
        self.downGradeCost = downGradeCost.clone();
    }
    

    pub fn getDownGradeCost(&mut self) -> String {
        return self.downGradeCost.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RTSLayerCompositePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayerCompositePaintable::RTSLayerCompositePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " RTSLayerCompositePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Paintable::default_struct(),
            upgradeCost: String::new(),
            downGradeCost: String::new(),
            UPGRADE: String::new(),
            DOWNGRADE: String::new(),
            upgradableRTSLayerHudPaintable: None,
        }
    }
}
impl std::ops::Deref for RTSLayerCompositePaintable {
    type Target = Paintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RTSLayerCompositePaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait RTSLayerCompositePaintableDyn: crate::org::allbinary::graphics::paint::Paintable::PaintableDyn {
    fn as_RTSLayerCompositePaintable(&self) -> &RTSLayerCompositePaintable;
    fn as_RTSLayerCompositePaintable_mut(&mut self) -> &mut RTSLayerCompositePaintable;
    fn update(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) { RTSLayerCompositePaintable::update(self.as_RTSLayerCompositePaintable_mut(), rtsLayer) }
    fn setUpgradeCost(&mut self, mut upgradeCost: String) { RTSLayerCompositePaintable::setUpgradeCost(self.as_RTSLayerCompositePaintable_mut(), upgradeCost) }
    fn getUpgradeCost(&mut self) -> String { RTSLayerCompositePaintable::getUpgradeCost(self.as_RTSLayerCompositePaintable_mut()) }
    fn setDownGradeCost(&mut self, mut downGradeCost: String) { RTSLayerCompositePaintable::setDownGradeCost(self.as_RTSLayerCompositePaintable_mut(), downGradeCost) }
    fn getDownGradeCost(&mut self) -> String { RTSLayerCompositePaintable::getDownGradeCost(self.as_RTSLayerCompositePaintable_mut()) }
}
impl RTSLayerCompositePaintableDyn for RTSLayerCompositePaintable {
    fn as_RTSLayerCompositePaintable(&self) -> &RTSLayerCompositePaintable { self }
    fn as_RTSLayerCompositePaintable_mut(&mut self) -> &mut RTSLayerCompositePaintable { self }
}

impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for RTSLayerCompositePaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for RTSLayerCompositePaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


