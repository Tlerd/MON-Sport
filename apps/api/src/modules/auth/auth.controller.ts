import {
  BadRequestException,
  Body,
  Controller,
  ForbiddenException,
  Get,
  HttpCode,
  Inject,
  Post,
  Req,
  Res,
  UnauthorizedException,
  UseGuards,
} from '@nestjs/common';
import {
  ConsentInput,
  errorMessage,
  LEGAL_DOCS_VERSION,
  LoginRequest,
  Messages,
  type ProvidersResponse,
  RegisterRequest,
  type SessionUser,
} from '@monsport/shared';
import type { Request, Response } from 'express';
import { Clock } from '../database/clock.js';
import { PrismaService } from '../database/prisma.service.js';
import { AccountsService } from './accounts.service.js';
import { NO_USER_HASH, refuseWhenThrottled, startSession } from './auth-helpers.js';
import { GOOGLE_CONFIG, type GoogleConfig } from './google.config.js';
import { Passwords } from './passwords.js';
import { SESSION_COOKIE } from './session.js';
import { type AuthedRequest, Roles, SessionGuard } from './session.guard.js';
import { toSessionUser } from './session-user.js';
import { ThrottleService } from './throttle.service.js';

@Controller('auth')
export class AuthController {
  constructor(
    private readonly prisma: PrismaService,
    private readonly clock: Clock,
    private readonly accounts: AccountsService,
    private readonly throttle: ThrottleService,
    private readonly passwords: Passwords,
    @Inject(GOOGLE_CONFIG) private readonly googleConfig: GoogleConfig,
  ) {}

  @Post('register')
  @HttpCode(201)
  async register(@Body() body: unknown, @Req() req: Request, @Res({ passthrough: true }) res: Response): Promise<SessionUser> {
    const input = RegisterRequest.safeParse(body);
    if (!input.success) throw new BadRequestException(errorMessage(input.error));
    refuseWhenThrottled(res, await this.throttle.consumeRegister(req.ip));
    const now = this.clock.now();
    const { consent: _consent, ...account } = input.data;
    const user = await this.accounts.create({ ...account, role: 'USER', consentAt: now, consentVersion: LEGAL_DOCS_VERSION, createdAt: now });
    startSession(res, user.id, this.clock.now());
    return toSessionUser(user);
  }

  @Post('login')
  @HttpCode(200)
  async login(@Body() body: unknown, @Req() req: Request, @Res({ passthrough: true }) res: Response): Promise<SessionUser> {
    const input = LoginRequest.safeParse(body);
    if (!input.success) throw new BadRequestException('Số điện thoại hoặc mật khẩu không hợp lệ');
    refuseWhenThrottled(res, await this.throttle.consumeLogin(input.data.phone, req.ip));
    const user = await this.prisma.user.findUnique({ where: { phone: input.data.phone } });
    const passwordOk = (await this.passwords.verify(user?.passwordHash ?? (await NO_USER_HASH), input.data.password)) && !!user?.passwordHash;
    if (!user || user.deletedAt || !passwordOk)
      throw new UnauthorizedException('Sai số điện thoại hoặc mật khẩu');
    await this.throttle.loginSucceeded(input.data.phone);
    if (user.lockedAt) throw new ForbiddenException('Tài khoản đã bị khóa. Liên hệ admin của MONSPORT');
    startSession(res, user.id, this.clock.now());
    return toSessionUser(user);
  }

  @Post('logout')
  @HttpCode(204)
  logout(@Res({ passthrough: true }) res: Response): void {
    res.clearCookie(SESSION_COOKIE, { path: '/' });
  }

  @Get('me')
  @UseGuards(SessionGuard)
  me(@Req() req: AuthedRequest): SessionUser {
    const { id, name, role, consentRequired } = req.user;
    return { id, name, role, consentRequired };
  }

  @Post('consent')
  @HttpCode(200)
  @UseGuards(SessionGuard)
  @Roles('OWNER', 'USER', 'STAFF')
  async consent(@Body() body: unknown, @Req() req: AuthedRequest): Promise<SessionUser> {
    if (!ConsentInput.safeParse(body).success) throw new BadRequestException(Messages.consent);
    const active = { id: req.user.id, lockedAt: null, deletedAt: null };
    await this.prisma.user.updateMany({
      where: { ...active, OR: [{ consentVersion: null }, { consentVersion: { not: LEGAL_DOCS_VERSION } }] },
      data: { consentAt: this.clock.now(), consentVersion: LEGAL_DOCS_VERSION },
    });
    const user = await this.prisma.user.findUnique({ where: active });
    if (!user) throw new UnauthorizedException('Bạn cần đăng nhập');
    return toSessionUser(user);
  }

  @Get('providers')
  providers(): ProvidersResponse {
    return { google: this.googleConfig.enabled };
  }
}
