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
// package org.allbinary.image.gui
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::*;
// use crate::java::awt::image::BufferedImage::BufferedImage;
// use crate::java::awt::image::RenderedImage::RenderedImage;
use crate::java::io::File::File;
// use crate::javax::imageio::ImageIO::ImageIO;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::media::image::BufferedImageUtil2::BufferedImageUtil2;
use crate::org::allbinary::media::image::ImageProcessorInput::ImageProcessorInput;
use crate::org::allbinary::media::image::ImageProcessorInputCompositeInterface::ImageProcessorInputCompositeInterface;
use crate::org::allbinary::media::image::ImageStrings::ImageStrings;
use crate::org::allbinary::media::image::MirrorImageUtil::MirrorImageUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JCheckBox::JCheckBox;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::JLayeredPane::JLayeredPane;
// use crate::javax::swing::JPanel::JPanel;
use crate::java::lang::Thread::*;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct MirrorSpriteImageJPanel {
    pub base: JPanel,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub imageStrings: Option<Rc<RefCell<ImageStrings>>>,
    pub imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>,
    pub result: Option<Rc<RefCell<BufferedImage>>>,
    pub generateJButton: Option<Rc<RefCell<JButton>>>,
    pub horizontalJCheckBox: Option<Rc<RefCell<JCheckBox>>>,
    pub imageHeightIsFrameSizeJCheckBox: Option<Rc<RefCell<JCheckBox>>>,
    pub jLabel2: Option<Rc<RefCell<JLabel>>>,
    pub jLayeredPane1: Option<Rc<RefCell<JLayeredPane>>>,
    pub jPanel1: Option<Rc<RefCell<JPanel>>>,
    pub jPanel2: Option<Rc<RefCell<JPanel>>>,
    pub jPanel3: Option<Rc<RefCell<JPanel>>>,
    pub verticleJCheckBox: Option<Rc<RefCell<JCheckBox>>>,
    pub writeOverOriginalJCheckBox: Option<Rc<RefCell<JCheckBox>>>,
}

impl ImageProcessorInputCompositeInterface for MirrorSpriteImageJPanel {
    fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> { Self::getImageProcessorInput(self) }
    fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) { Self::setImageProcessorInput(self, imageProcessorInput) }
}

impl MirrorSpriteImageJPanel {
    

    pub fn new_struct(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            logUtil: None,
            commonStrings: None,
            imageStrings: None,
            imageProcessorInput: None,
            result: None,
            generateJButton: None,
            horizontalJCheckBox: None,
            imageHeightIsFrameSizeJCheckBox: None,
            jLabel2: None,
            jLayeredPane1: None,
            jPanel1: None,
            jPanel2: None,
            jPanel3: None,
            verticleJCheckBox: None,
            writeOverOriginalJCheckBox: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.imageStrings = ImageStrings::getInstance();
        // super(...) is in the struct literal above
        jcall!(this.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
        this.initComponents();
        this.imageProcessorInput = imageProcessorInput.clone();
        this
    }

    pub fn new(mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(imageProcessorInput))))
    }
    

    pub fn process(&mut self) {
        jcall!(MirrorSpriteImageJPanelAnonymous4::new(self as *const Self as *mut Self, None)).start();
    }
    

    pub fn initComponents(&mut self) {
        self.jLayeredPane1 = JLayeredPane::new();
        self.jPanel1 = MirrorSpriteImageJPanelAnonymous3::new(self as *const Self as *mut Self, None).map(|reference| Rc::new(RefCell::new(Rc::try_unwrap(reference).ok().expect("new object is not shared").into_inner().base)));
        self.jPanel2 = JPanel::new();
        self.imageHeightIsFrameSizeJCheckBox = JCheckBox::new();
        self.horizontalJCheckBox = JCheckBox::new();
        self.verticleJCheckBox = JCheckBox::new();
        self.writeOverOriginalJCheckBox = JCheckBox::new();
        self.generateJButton = JButton::new();
        self.jPanel3 = JPanel::new();
        self.jLabel2 = JLabel::new();
        let mut jPanel1Layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.jPanel1.clone());
        jcall!(self.jPanel1).setLayout(jPanel1Layout.clone());
        jcall!(jPanel1Layout).setHorizontalGroup(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(0, 507, i16::MAX.clone()));
        jcall!(jPanel1Layout).setVerticalGroup(jcall!(jcall!(jPanel1Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(0, 230, i16::MAX.clone()));
        jcall!(self.imageHeightIsFrameSizeJCheckBox).setSelected(true);
        jcall!(self.imageHeightIsFrameSizeJCheckBox).setText(String::from("Image Height Is Frame Size"));
        jcall!(self.imageHeightIsFrameSizeJCheckBox).setEnabled(false);
        jcall!(self.imageHeightIsFrameSizeJCheckBox).addActionListener(MirrorSpriteImageJPanelAnonymous2::new(self as *const Self as *mut Self, None));
        jcall!(self.horizontalJCheckBox).setSelected(true);
        jcall!(self.horizontalJCheckBox).setText(String::from("Horizontal"));
        jcall!(self.horizontalJCheckBox).setEnabled(false);
        jcall!(self.verticleJCheckBox).setText(String::from("Verticle"));
        jcall!(self.verticleJCheckBox).setEnabled(false);
        jcall!(self.writeOverOriginalJCheckBox).setText(String::from("Write Over Original"));
        jcall!(self.generateJButton).setText(String::from("Generate"));
        jcall!(self.generateJButton).addActionListener(MirrorSpriteImageJPanelAnonymous1::new(self as *const Self as *mut Self, None));
        let mut jPanel2Layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.jPanel2.clone());
        jcall!(self.jPanel2).setLayout(jPanel2Layout.clone());
        jcall!(jPanel2Layout).setHorizontalGroup(jcall!(jcall!(jPanel2Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jPanel2Layout).createSequentialGroup()).addContainerGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())).add(self.verticleJCheckBox.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).UNRELATED.clone(); java_field }).clone())).add(self.horizontalJCheckBox.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.imageHeightIsFrameSizeJCheckBox.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.writeOverOriginalJCheckBox.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.generateJButton.clone())));
        jcall!(jPanel2Layout).setVerticalGroup(jcall!(jcall!(jPanel2Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jPanel2Layout).createSequentialGroup()).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jPanel2Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).BASELINE.clone(); java_field }).clone())).add(self.imageHeightIsFrameSizeJCheckBox.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())).add(self.horizontalJCheckBox.clone())).add(self.verticleJCheckBox.clone())).add(self.writeOverOriginalJCheckBox.clone())).add(self.generateJButton.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), 25, ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone()))).addContainerGap()));
        jcall!(self.jLabel2).setText(String::from("Results:"));
        let mut jPanel3Layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(self.jPanel3.clone());
        jcall!(self.jPanel3).setLayout(jPanel3Layout.clone());
        jcall!(jPanel3Layout).setHorizontalGroup(jcall!(jcall!(jPanel3Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jPanel3Layout).createSequentialGroup()).add(self.jLabel2.clone())).addContainerGap(448, i16::MAX.clone())));
        jcall!(jPanel3Layout).setVerticalGroup(jcall!(jcall!(jPanel3Layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(self.jLabel2.clone()));
        let mut layout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(None /* Java this: a &mut self method has no Rc of itself */);
        self.setLayout(layout.clone());
        jcall!(layout).setHorizontalGroup(jcall!(jcall!(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).addContainerGap()).add(self.jPanel3.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())).addContainerGap())).add(self.jPanel1.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())).add(jcall!(jcall!(jcall!(layout).createSequentialGroup()).add(self.jPanel2.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addContainerGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())));
        jcall!(layout).setVerticalGroup(jcall!(jcall!(layout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(layout).createSequentialGroup()).add(self.jPanel2.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), 25, ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.jPanel3.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(self.jPanel1.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())));
    }
    

    pub fn generateJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        self.process();
    }
    

    pub fn imageHeightIsFrameSizeJCheckBoxActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
    }
    

    pub fn getImageProcessorInput(&mut self) -> Option<Rc<RefCell<ImageProcessorInput>>> {
        return self.imageProcessorInput.clone();
    }
    

    pub fn setImageProcessorInput(&mut self, mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>) {
        self.imageProcessorInput = imageProcessorInput.clone();
    }
}
impl std::ops::Deref for MirrorSpriteImageJPanel {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MirrorSpriteImageJPanel {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct MirrorSpriteImageJPanelAnonymous1 {
    pub base: ActionListener,
    pub jouter: *mut MirrorSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>,
}


impl MirrorSpriteImageJPanelAnonymous1 {

    pub fn new_struct(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).generateJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for MirrorSpriteImageJPanelAnonymous1 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MirrorSpriteImageJPanelAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct MirrorSpriteImageJPanelAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut MirrorSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>,
}


impl MirrorSpriteImageJPanelAnonymous2 {

    pub fn new_struct(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).imageHeightIsFrameSizeJCheckBoxActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for MirrorSpriteImageJPanelAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MirrorSpriteImageJPanelAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct MirrorSpriteImageJPanelAnonymous3 {
    pub base: JPanel,
    pub jouter: *mut MirrorSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>,
}


impl MirrorSpriteImageJPanelAnonymous3 {

    pub fn new_struct(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: JPanel::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
            if (unsafe { &mut *self.jouter }).result.is_some() {
                jcall!(graphics).as_Graphics_mut().drawImage((unsafe { &mut *self.jouter }).result.clone(), 0, 0, jcall!((unsafe { &mut *self.jouter }).result).getWidth(None), jcall!((unsafe { &mut *self.jouter }).result).getHeight(None), None);
            }
        }
}
impl std::ops::Deref for MirrorSpriteImageJPanelAnonymous3 {
    type Target = JPanel;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MirrorSpriteImageJPanelAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct MirrorSpriteImageJPanelAnonymous4 {
    pub base: Thread,
    pub jouter: *mut MirrorSpriteImageJPanel,
    pub jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>,
}

impl crate::Runnable for MirrorSpriteImageJPanelAnonymous4 {
    fn run(&mut self) { Self::run(self) }
}

impl MirrorSpriteImageJPanelAnonymous4 {

    pub fn new_struct(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Self {
        let mut this = Self {
            base: Thread::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut MirrorSpriteImageJPanel, jouter_rc: Option<Rc<RefCell<MirrorSpriteImageJPanel>>>) -> Option<Rc<RefCell<Self>>> {
        crate::java::lang::Thread::Thread::subclass(Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone())))))
    }
        

        pub fn run(&mut self) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut generatedBufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = Vec::new();
                let mut imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>> = (unsafe { &mut *self.jouter }).getImageProcessorInput();
                let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = jcall!(imageProcessorInput).getBufferedImageArray();
                for index in (0..(bufferedImageArray.len() as i32)) {
                    generatedBufferedImageArray = { let java_value = (jcall!(MirrorImageUtil::getInstance()).getImages(bufferedImageArray[(index) as usize].clone(), jcall!((unsafe { &mut *self.jouter }).verticleJCheckBox).isSelected(), jcall!((unsafe { &mut *self.jouter }).horizontalJCheckBox).isSelected())).clone(); java_value };
                    (unsafe { &mut *self.jouter }).result = { let java_value = (jcall!(BufferedImageUtil2::getInstance()).createSpriteImage(generatedBufferedImageArray.clone())).clone(); java_value };
                    jcall!((unsafe { &mut *self.jouter }).getParent()).repaint();
                    let mut file: Option<Rc<RefCell<File>>> = jcall!(imageProcessorInput).getFiles()[(index) as usize].clone();
                    if !jcall!((unsafe { &mut *self.jouter }).writeOverOriginalJCheckBox).isSelected() {
                        let mut filePath: String = jcall!(file).getAbsolutePath();
                        let mut extensionIndex: i32 = filePath.find(&({ let java_field = jcall!((unsafe { &mut *self.jouter }).imageStrings).PNG_EXTENSION.clone(); java_field }).clone()).map(|index| index as i32).unwrap_or(-1);
                        filePath = { let java_value = (format!("{}{}", format!("{}{}", filePath[(0) as usize..(extensionIndex) as usize].to_string(), String::from("_mirror")), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).imageStrings).PNG_EXTENSION.clone(); java_field }))).clone(); java_value };
                        jcall!(logUtil).putF(format!("{}{}", String::from("Renamed File: "), filePath), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone());
                        file = File::new1(filePath.clone());
                    }
                    let mut isWritten: bool = ImageIO::write(((unsafe { &mut *self.jouter }).result).clone() /* as RenderedImage */, ({ let java_field = jcall!((unsafe { &mut *self.jouter }).imageStrings).PNG.clone(); java_field }).clone(), file.clone());
                    jcall!(logUtil).putF(format!("{}{}", format!("{}{}", format!("{}{}", String::from("File: "), { match (file).clone() { Some(java_reference) => java_reference.borrow_mut().toString(), None => String::from("null") } }), String::from(" Wrote: ")), isWritten), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone());
                }
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                jcall!(logUtil).put(({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!((unsafe { &mut *self.jouter }).commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }
}
impl std::ops::Deref for MirrorSpriteImageJPanelAnonymous4 {
    type Target = Thread;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MirrorSpriteImageJPanelAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



